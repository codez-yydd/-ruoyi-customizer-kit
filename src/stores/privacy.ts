import type { CustomizeParams } from '@/types'

const sensitive = [
  'admin_password', 'db_password', 'redis_password', 'nacos_password', 'mail_password',
  'wx_appsecret', 'pay_api_key', 'pay_api_v3_key', 'oss_access_key', 'oss_secret_key',
  'sms_access_key', 'sms_secret_key', 'jwt_secret', 'aes_secret'
] as const satisfies readonly (keyof CustomizeParams)[]

// 始终返回副本，避免保存历史记录时清空正在执行的参数。
export function withoutSecrets(params: CustomizeParams): CustomizeParams {
  const copy = { ...params }
  for (const key of sensitive) copy[key] = ''
  return copy
}

export function hasSecrets(params: CustomizeParams): boolean {
  return sensitive.some(key => Boolean(params[key]))
}
