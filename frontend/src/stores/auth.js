import { defineStore } from 'pinia'
import axios from 'axios'

const API_BASE = '/api'

export const useAuthStore = defineStore('auth', {
  state: () => ({
    token: localStorage.getItem('token') || null,
    userId: localStorage.getItem('userId') || null,
    username: localStorage.getItem('username') || null,
    role: localStorage.getItem('role') || null
  }),

  getters: {
    isLoggedIn: (state) => !!state.token,
    isAdmin: (state) => state.role === 'admin'
  },

  actions: {
    async login(username, password) {
      const res = await axios.post(`${API_BASE}/auth/login`, { username, password })
      this.setAuth(res.data)
      return res.data
    },

    async register(username, password) {
      const res = await axios.post(`${API_BASE}/auth/register`, { username, password })
      this.setAuth(res.data)
      return res.data
    },

    setAuth(data) {
      this.token = data.token
      this.userId = data.user_id
      this.username = data.username
      this.role = data.role
      localStorage.setItem('token', data.token)
      localStorage.setItem('userId', data.user_id)
      localStorage.setItem('username', data.username)
      localStorage.setItem('role', data.role)
    },

    logout() {
      this.token = null
      this.userId = null
      this.username = null
      this.role = null
      localStorage.removeItem('token')
      localStorage.removeItem('userId')
      localStorage.removeItem('username')
      localStorage.removeItem('role')
    }
  }
})
