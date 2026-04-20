<template>
  <div class="dashboard">
    <!-- 顶部导航 -->
    <div class="nav-bar">
      <div class="nav-left">
        <span class="logo">💧 喝水追踪</span>
      </div>
      <div class="nav-right">
        <el-button text @click="$router.push('/weekly')">📊 周报</el-button>
        <el-button text @click="$router.push('/settings')">⚙️ 设置</el-button>
        <el-button text @click="handleLogout">🚪 退出</el-button>
      </div>
    </div>

    <div class="content">
      <!-- 状态卡片 -->
      <el-card class="status-card">
        <div class="status-header">
          <span class="date">{{ status?.date || today }}</span>
          <el-button text @click="loadData">
            <el-icon><Refresh /></el-icon>
          </el-button>
        </div>
        
        <div class="status-main">
          <div class="water-amount">
            <span class="num">{{ status?.total_ml || 0 }}</span>
            <span class="unit">ml</span>
          </div>
          <div class="progress-info">
            <el-progress 
              :percentage="pct" 
              :stroke-width="12"
              :color="progressColor"
            />
            <span class="goal">目标: {{ status?.goal_ml || 2000 }}ml</span>
          </div>
        </div>

        <div v-if="status?.remaining > 0" class="remaining">
          还差 <strong>{{ status?.remaining }}</strong> ml 达标 💪
        </div>
        <div v-else class="met">
          🎉 今日已达标！
        </div>
      </el-card>

      <!-- 快速添加 -->
      <el-card class="add-card">
        <div class="add-header">快速添加</div>
        <div class="quick-add">
          <el-button 
            v-for="amount in quickAmounts" 
            :key="amount"
            type="primary" 
            plain
            @click="handleAdd(amount)"
            :loading="adding === amount"
          >
            +{{ amount }}ml
          </el-button>
        </div>
        
        <div class="custom-add">
          <el-input-number 
            v-model="customAmount" 
            :min="1" 
            :max="2000"
            size="large"
          />
          <el-button 
            type="primary" 
            size="large"
            @click="handleAdd(customAmount)"
            :loading="adding === customAmount"
          >
            添加
          </el-button>
        </div>
      </el-card>

      <!-- 今日明细 -->
      <el-card class="log-card">
        <template #header>
          <span>今日明细</span>
        </template>
        
        <el-empty v-if="!report?.logs?.length" description="今天还没有喝水记录" />
        
        <el-timeline v-else>
          <el-timeline-item 
            v-for="log in report.logs" 
            :key="log.time"
            :timestamp="log.time"
            placement="top"
          >
            +{{ log.amount_ml }}ml 💧
          </el-timeline-item>
        </el-timeline>
      </el-card>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Refresh } from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'
import { useWaterStore } from '@/stores/water'
import dayjs from 'dayjs'

const router = useRouter()
const authStore = useAuthStore()
const waterStore = useWaterStore()

const today = dayjs().format('YYYY-MM-DD')
const customAmount = ref(300)
const adding = ref(null)

const quickAmounts = [100, 200, 300, 500]

const status = computed(() => waterStore.status)
const report = computed(() => waterStore.report)

const pct = computed(() => {
  if (!status.value) return 0
  const { total_ml, goal_ml } = status.value
  return Math.min(100, Math.round((total_ml / goal_ml) * 100))
})

const progressColor = computed(() => {
  if (pct.value >= 100) return '#67c23a'
  if (pct.value >= 60) return '#409eff'
  return '#f56c6c'
})

const loadData = async () => {
  try {
    await Promise.all([
      waterStore.getStatus(),
      waterStore.getReport()
    ])
  } catch (err) {
    ElMessage.error('获取数据失败')
  }
}

const handleAdd = async (amount) => {
  adding.value = amount
  try {
    await waterStore.addWater(amount)
    ElMessage.success(`已添加 ${amount}ml`)
  } catch (err) {
    ElMessage.error(err.response?.data?.error || '添加失败')
  } finally {
    adding.value = null
  }
}

const handleLogout = () => {
  authStore.logout()
  router.push('/login')
}

onMounted(() => {
  loadData()
})
</script>

<style scoped>
.dashboard {
  min-height: 100vh;
}

.nav-bar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 24px;
  background: rgba(255, 255, 255, 0.95);
  box-shadow: 0 2px 12px rgba(0, 0, 0, 0.1);
}

.logo {
  font-size: 20px;
  font-weight: bold;
}

.nav-right .el-button {
  margin-left: 8px;
}

.content {
  max-width: 600px;
  margin: 24px auto;
  padding: 0 16px;
}

.status-card {
  margin-bottom: 16px;
}

.status-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
}

.date {
  font-size: 14px;
  color: #666;
}

.status-main {
  margin-bottom: 16px;
}

.water-amount {
  text-align: center;
  margin-bottom: 16px;
}

.water-amount .num {
  font-size: 64px;
  font-weight: bold;
  color: #409eff;
}

.water-amount .unit {
  font-size: 24px;
  color: #666;
  margin-left: 8px;
}

.progress-info {
  margin-bottom: 8px;
}

.goal {
  display: block;
  text-align: center;
  margin-top: 8px;
  color: #666;
}

.remaining, .met {
  text-align: center;
  font-size: 16px;
  padding: 12px;
  border-radius: 8px;
  background: #f5f7fa;
}

.met {
  background: #f0f9eb;
  color: #67c23a;
}

.add-card {
  margin-bottom: 16px;
}

.add-header {
  font-size: 14px;
  color: #666;
  margin-bottom: 12px;
}

.quick-add {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
  flex-wrap: wrap;
}

.quick-add .el-button {
  flex: 1;
  min-width: 70px;
}

.custom-add {
  display: flex;
  gap: 8px;
}

.custom-add .el-input-number {
  flex: 1;
}

.custom-add .el-button {
  min-width: 80px;
}

.log-card {
  margin-bottom: 16px;
}
</style>
