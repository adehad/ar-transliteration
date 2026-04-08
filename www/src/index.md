# ALA-LC Arabic Transliterator

Type or paste Arabic text below to see the ALA-LC romanization in real-time.

<div id="transliterator">
  <div class="input-group">
    <label for="arabic-input">Arabic Text</label>
    <textarea id="arabic-input" dir="rtl" placeholder="اكتب هنا..."></textarea>
  </div>

  <div class="config-group">
    <label for="font-select">Arabic font:</label>
    <select id="font-select">
      <option value="Amiri">Amiri</option>
      <option value="Noto Naskh Arabic">Noto Naskh Arabic</option>
    </select>
  </div>

  <div class="config-group">
    <label>
      <input type="checkbox" id="strict-toggle" checked />
      Strict ALA-LC
    </label>
    <div id="advanced-options" style="display: none;">
      <label>
        <input type="checkbox" id="tanwin-toggle" />
        Romanize tanwīn
      </label>
      <label>
        <input type="checkbox" id="assimilate-toggle" />
        Assimilate sun letters
      </label>
    </div>
  </div>

  <div class="output-group">
    <label for="latin-output">Romanization</label>
    <div id="latin-output" dir="ltr"></div>
  </div>

  <div class="examples">
    <strong>Examples:</strong>
    <button class="example-btn" data-text="كَتَبَ">كَتَبَ</button>
    <button class="example-btn" data-text="مُحَمَّد">مُحَمَّد</button>
    <button class="example-btn" data-text="الشَّمْس">الشَّمْس</button>
    <button class="example-btn" data-text="بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ">بِسْمِ ٱللَّهِ</button>
  </div>
</div>
