const { invoke } = window.__TAURI__.core;

let counterDisplay;

// 数値の更新
async function updateDisplay() {
  const value = await invoke("get_value");
  counterDisplay.textContent = value;
}

// Adder
async function increment() {
  const value = await invoke("increment");
  counterDisplay.textContent = value;
}

// Subtractor
async function decrement() {
  const value = await invoke("decrement");
  counterDisplay.textContent = value;
}

// 60～180のランダムな値を送信する関数
async function sendRandom() {
  const randomValue = Math.floor(Math.random() * (180 - 60 + 1)) + 60;
  const value = await invoke("set_value", { value: randomValue });
  counterDisplay.textContent = value;
}

window.addEventListener("DOMContentLoaded", () => {
  counterDisplay = document.querySelector("#counter-display");
  
  // 初期値を取得
  updateDisplay();
  
  // ボタンのイベントリスナーを設定
  document.querySelector("#increment-btn").addEventListener("click", increment);
  document.querySelector("#decrement-btn").addEventListener("click", decrement);
  document.querySelector("#random-btn").addEventListener("click", sendRandom);
});
