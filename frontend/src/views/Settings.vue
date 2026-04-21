<template>
  <div class="dashboard">
    <!-- 顶部导航 -->
    <div class="nav-bar">
      <div class="nav-left">
        <el-button text @click="$router.push('/')">
          <el-icon><Back /></el-icon>
          返回
        </el-button>
        <span class="logo">⚙️ 设置</span>
      </div>
    </div>

    <div class="content">
      <el-card class="settings-card">
        <template #header>
          <span>喝水设置</span>
        </template>

        <el-form :model="form" label-width="120px">
          <el-form-item label="每日目标">
            <el-input-number 
              v-model="form.goal_ml" 
              :min="500" 
              :max="5000" 
              :step="100"
            />
            <span class="unit">ml</span>
          </el-form-item>

          <el-form-item label="提醒开始">
            <el-time-select
              v-model="form.reminder_start_hour"
              start="06:00"
              step="00:30"
              end="12:00"
            />
          </el-form-item>

          <el-form-item label="提醒结束">
            <el-time-select
              v-model="form.reminder_end_hour"
              start="17:00"
              step="00:30"
              end="23:00"
            />
          </el-form-item>

          <el-form-item label="午休免打扰">
            <el-time-select
              v-model="form.reminder_lunch_start"
              start="11:00"
              step="00:30"
              end="14:00"
              style="width: 100px"
            />
            <span style="margin: 0 8px; color: #666">至</span>
            <el-time-select
              v-model="form.reminder_lunch_end"
              start="11:00"
              step="00:30"
              end="15:00"
              style="width: 100px"
            />
            <span style="margin-left: 8px; color: #999; font-size: 12px">提醒时段内避开此时段</span>
          </el-form-item>

          <el-form-item>
            <el-button type="primary" @click="handleSave" :loading="saving">
              保存设置
            </el-button>
          </el-form-item>
        </el-form>
      </el-card>

      <!-- 管理员面板 -->
      <el-card v-if="authStore.isAdmin" class="admin-card">
        <template #header>
          <span>👑 管理员面板</span>
        </template>

        <el-button type="primary" @click="loadUsers" :loading="loadingUsers">
          刷新用户列表
        </el-button>

        <el-table v-if="users.length" :data="users" style="margin-top: 16px">
          <el-table-column prop="username" label="用户名" />
          <el-table-column prop="role" label="角色">
            <template #default="{ row }">
              <el-tag :type="row.role === 'admin' ? 'danger' : 'success'">
                {{ row.role }}
              </el-tag>
            </template>
          </el-table-column>
          <el-table-column prop="created_at" label="注册时间">
            <template #default="{ row }">
              {{ formatDate(row.created_at) }}
            </template>
          </el-table-column>
        </el-table>
      </el-card>

      <!-- 用户信息 -->
      <el-card class="user-card">
        <template #header>
          <span>👤 用户信息</span>
        </template>
        <div class="user-info">
          <p><strong>用户名：</strong>{{ authStore.username }}</p>
          <p><strong>角色：</strong>{{ authStore.role }}</p>
        </div>
      </el-card>
    </div>
  </div>
</template>

<script setup>
import { ref, reactive, onMounted } from 'vue'
import { Back } from '@element-plus/icons-vue'
import { ElMessage } from 'element-plus'
import { useAuthStore } from '@/stores/auth'
import { useWaterStore } from '@/stores/water'
import dayjs from 'dayjs'

const authStore = useAuthStore()
const waterStore = useWaterStore()

const form = reactive({
  goal_ml: 2000,
  reminder_start_hour: '08:00',
  reminder_end_hour: '20:00',
  reminder_lunch_start: '12:00',
  reminder_lunch_end: '13:00'
})

const saving = ref(false)
const users = ref([])
const loadingUsers = ref(false)

const loadUsers = async () => {
  loadingUsers.value = true
  try {
    const res = await waterStore.getUsers()
    users.value = res.users || []
  } catch (err) {
    ElMessage.error('获取用户列表失败')
  } finally {
    loadingUsers.value = false
  }
}

const handleSave = async () => {
  saving.value = true
  try {
    await waterStore.updateSettings({
      goal_ml: form.goal_ml,
      reminder_start_hour: parseInt(form.reminder_start_hour.split(':')[0]),
      reminder_end_hour: parseInt(form.reminder_end_hour.split(':')[0]),
      reminder_lunch_start: parseInt(form.reminder_lunch_start.split(':')[0]),
      reminder_lunch_end: parseInt(form.reminder_lunch_end.split(':')[0])
    })
    ElMessage.success('设置已保存')
  } catch (err) {
    ElMessage.error('保存失败')
  } finally {
    saving.value = false
  }
}

const formatDate = (dateStr) => {
  return dayjs(dateStr).format('YYYY-MM-DD HH:mm')
}

const loadSettings = async () => {
  try {
    await waterStore.getSettings()
    if (waterStore.settings) {
      form.goal_ml = waterStore.settings.goal_ml
      form.reminder_start_hour = `${String(waterStore.settings.reminder_start_hour).padStart(2, '0')}:00`
      form.reminder_end_hour = `${String(waterStore.settings.reminder_end_hour).padStart(2, '0')}:00`
      form.reminder_lunch_start = `${String(waterStore.settings.reminder_lunch_start || 12).padStart(2, '0')}:00`
      form.reminder_lunch_end = `${String(waterStore.settings.reminder_lunch_end || 13).padStart(2, '0')}:00`
    }
  } catch (err) {
    console.error(err)
  }
}

onMounted(() => {
  loadSettings()
  if (authStore.isAdmin) {
    loadUsers()
  }
})
</script>

<style scoped>
.nav-bar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 24px;
  background: rgba(255, 255, 255, 0.95);
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.1);
}

.nav-left {
  display: flex;
  align-items: center;
  gap: 12px;
}

.logo {
  font-size: 20px;
  font-weight: bold;
}

.content {
  max-width: 600px;
  margin: 24px auto;
  padding: 0 16px;
}

.settings-card,
.admin-card,
.user-card {
  margin-bottom: 16px;
}

.unit {
  margin-left: 8px;
  color: #666;
}

.user-info p {
  margin: 8px 0;
}
</style>
