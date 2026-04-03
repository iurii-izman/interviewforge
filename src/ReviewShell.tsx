export default function ReviewShell() {
  return (
    <section class="shell shell-review">
      <h2 class="shell-heading">Разбор сессии</h2>
      <p class="shell-lead">
        После «Завершить» здесь будет полный транскрипт с выделенными вопросами, черновики ответов, заметки, сводка
        стоимости и экспорт в Markdown. Пока данные не подтягиваются из SQLite — экран закладывает структуру продукта.
      </p>

      <div class="review-grid">
        <article class="review-card">
          <h3 class="review-card-title">Транскрипт</h3>
          <p class="settings-muted">Полная лента partial/final и отметки вопросов.</p>
        </article>
        <article class="review-card">
          <h3 class="review-card-title">Вопросы и подсказки</h3>
          <p class="settings-muted">Извлечённые вопросы и сохранённые ответы ассистента.</p>
        </article>
        <article class="review-card">
          <h3 class="review-card-title">Заметки и теги</h3>
          <p class="settings-muted">Ручные поля к сессии.</p>
        </article>
        <article class="review-card">
          <h3 class="review-card-title">Стоимость</h3>
          <p class="settings-muted">Сводка по событиям стоимости за сессию.</p>
        </article>
        <article class="review-card review-card-wide">
          <h3 class="review-card-title">Экспорт</h3>
          <p class="settings-muted">Markdown-отчёт — в вехе «Review и экспорт».</p>
          <button type="button" class="shell-btn-add" disabled>
            Скачать Markdown (скоро)
          </button>
        </article>
      </div>
    </section>
  );
}
