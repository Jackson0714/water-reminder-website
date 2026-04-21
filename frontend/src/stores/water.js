import { defineStore } from 'pinia'
import axios from 'axios'

const API_BASE = '/api'

export const useWaterStore = defineStore('water', {
  state: () => ({
    status: null,
    report: null,
    weeklyReport: null,
    settings: null
  }),

  actions: {
    getAuthHeaders() {
      const token = localStorage.getItem('token')
      return { Authorization: `Bearer ${token}` }
    },

    async addWater(amountMl) {
      const res = await axios.post(
        `${API_BASE}/water/add`,
        { amount_ml: amountMl },
        { headers: this.getAuthHeaders() }
      )
      await Promise.all([this.getStatus(), this.getReport()])
      return res.data
    },

    async getStatus() {
      const res = await axios.get(
        `${API_BASE}/water/status`,
        { headers: this.getAuthHeaders() }
      )
      this.status = res.data
      return res.data
    },

    async getReport() {
      const res = await axios.get(
        `${API_BASE}/water/report`,
        { headers: this.getAuthHeaders() }
      )
      this.report = res.data
      return res.data
    },

    async getWeeklyReport() {
      const res = await axios.get(
        `${API_BASE}/water/weekly`,
        { headers: this.getAuthHeaders() }
      )
      this.weeklyReport = res.data
      return res.data
    },

    async getSettings() {
      const res = await axios.get(
        `${API_BASE}/admin/settings`,
        { headers: this.getAuthHeaders() }
      )
      this.settings = res.data
      return res.data
    },

    async updateSettings(settings) {
      const res = await axios.post(
        `${API_BASE}/admin/settings`,
        settings,
        { headers: this.getAuthHeaders() }
      )
      await this.getSettings()
      return res.data
    },

    async getUsers() {
      const res = await axios.get(
        `${API_BASE}/admin/users`,
        { headers: this.getAuthHeaders() }
      )
      return res.data
    }
  }
})
