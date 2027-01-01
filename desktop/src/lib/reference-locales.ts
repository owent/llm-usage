const keys=['dashboard.priceReference','cost.unitPrices','cost.unitPriceHint','cost.noUnitPrice','cost.cacheWrite5m','cost.cacheWrite1h','cost.contextTier','chart.totalMissing','cost.detailLimited','quota.details'];
const phrases:Record<string,string[]>={
  'zh-CN':['采用当前可用价目，分币种展示；仅为 API 参考。','查看模型单价','每百万 token；展示实际匹配价目及上下文档位，— 表示该项单价缺失。','暂无适用单价','缓存写入 · 5分钟','缓存写入 · 1小时','输入上下文 ≥ {count} token','完整总 token 未提供','部分历史明细已过期，参考金额仅覆盖仍保留的明细。','额度详情'],
  'zh-TW':['採用目前可用價目，分幣種顯示；僅供 API 參考。','查看模型單價','每百萬 token；顯示實際匹配價目與上下文級距，— 表示該項單價缺失。','暫無適用單價','快取寫入 · 5分鐘','快取寫入 · 1小時','輸入上下文 ≥ {count} token','未提供完整總 token','部分歷史明細已過期，參考金額僅涵蓋保留的明細。','額度詳情'],
  en:['Current available rates, per currency; API reference only.','View model unit prices','Per million tokens; matched rates and context tiers. — means no rate for this component.','No applicable unit price','Cache write · 5 min','Cache write · 1 hour','Input context ≥ {count} tokens','Complete total tokens not provided','Some historical details have expired; reference amounts cover retained details only.','Quota details'],
  ja:['現在利用できる料金を通貨別に表示。API の参考額です。','モデル単価を見る','100万 token あたり。実際に適用した料金とコンテキスト区分を表示。— は単価なし。','適用できる単価なし','キャッシュ書込 · 5分','キャッシュ書込 · 1時間','入力コンテキスト ≥ {count} token','完全な合計 token は未提供','過去の一部明細は期限切れです。参考額は保持された明細のみ対象です。','枠の詳細'],
  ko:['현재 사용 가능한 요금을 통화별로 표시합니다. API 참고 금액입니다.','모델 단가 보기','백만 token당 실제 적용 요금과 컨텍스트 구간입니다. —는 해당 단가가 없음을 뜻합니다.','적용 가능한 단가 없음','캐시 쓰기 · 5분','캐시 쓰기 · 1시간','입력 컨텍스트 ≥ {count} token','전체 token 합계가 제공되지 않음','일부 과거 상세 기록이 만료되었습니다. 참고 금액은 보존된 기록만 포함합니다.','할당량 상세'],
  es:['Tarifas actuales disponibles por moneda; solo referencia de API.','Ver precios unitarios','Por millón de tokens; tarifas aplicadas y tramos de contexto. — indica una tarifa ausente.','Sin precio unitario aplicable','Escritura de caché · 5 min','Escritura de caché · 1 hora','Contexto de entrada ≥ {count} tokens','No se proporcionó el total completo de tokens','Algunos detalles históricos han caducado; los importes solo cubren los conservados.','Detalles de cuota'],
  fr:['Tarifs disponibles actuels par devise ; référence API uniquement.','Voir les prix unitaires','Par million de tokens ; tarifs appliqués et seuils de contexte. — indique un tarif absent.','Aucun prix unitaire applicable','Écriture cache · 5 min','Écriture cache · 1 heure','Contexte d’entrée ≥ {count} tokens','Total complet de tokens non fourni','Certains détails historiques ont expiré ; seuls les détails conservés sont couverts.','Détails du quota'],
  de:['Aktuell verfügbare Tarife je Währung; nur API-Referenz.','Modellpreise ansehen','Je Million Tokens; angewandte Preise und Kontextstufen. — bedeutet kein Preis für diesen Anteil.','Kein anwendbarer Einzelpreis','Cache-Schreiben · 5 Min.','Cache-Schreiben · 1 Std.','Eingabekontext ≥ {count} Tokens','Vollständige Token-Summe nicht angegeben','Einige historische Details sind abgelaufen; Beträge umfassen nur aufbewahrte Details.','Kontingentdetails'],
  'pt-BR':['Tarifas atuais disponíveis por moeda; apenas referência de API.','Ver preços unitários','Por milhão de tokens; tarifas aplicadas e faixas de contexto. — indica uma tarifa ausente.','Sem preço unitário aplicável','Gravação de cache · 5 min','Gravação de cache · 1 hora','Contexto de entrada ≥ {count} tokens','Total completo de tokens não informado','Alguns detalhes históricos expiraram; os valores cobrem apenas os registros preservados.','Detalhes da cota'],
  ru:['Текущие доступные тарифы по валютам; только справочная оценка API.','Посмотреть цены моделей','За миллион токенов; применённые тарифы и пороги контекста. — означает отсутствие тарифа.','Подходящего тарифа нет','Запись кэша · 5 мин','Запись кэша · 1 час','Входной контекст ≥ {count} токенов','Полное число токенов не предоставлено','Некоторые исторические записи удалены по сроку хранения; оценка охватывает только сохранённые записи.','Подробности квоты'],
};
const titles:Record<string,string>={'zh-CN':'API按量付费价格参考','zh-TW':'API 按量付費價格參考',en:'API pay-as-you-go price reference',ja:'API 従量課金の参考額',ko:'API 종량제 가격 참고',es:'Referencia de precios API por uso',fr:'Référence des tarifs API à l’usage',de:'API-Preisreferenz nach Verbrauch','pt-BR':'Referência de preços API por uso',ru:'Справочная стоимость API по использованию'};
// Use one-line short titles to match metric-card height; retain full titles in tooltips.
const shortTitles:Record<string,string>={'zh-CN':'API 参考费用','zh-TW':'API 參考費用',en:'API ref. cost',ja:'API 参考額',ko:'API 참고 요금',es:'Costo API ref.',fr:'Coût API réf.',de:'API-Referenz','pt-BR':'Custo API ref.',ru:'Справка API'};
const statusKeys=['cost.reason.no_known_usage','cost.reason.no_provider','cost.reason.no_model','cost.reason.channel_unknown','cost.reason.no_price_row','cost.reason.tier_ambiguous','cost.reason.token_anomaly','cost.reason.internal_overflow','cost.reason.other','cost.partialHint','cost.fxHint'];
const statuses:Record<string,string[]>={
  'zh-CN':['来源未提供可计价 token','供应商未知','模型未知','渠道或币种不明确','没有适用的模型价目','上下文档位未知','token 数据异常','金额超出计算范围','未知原因','部分估算：输入拆分、输出或价格分项缺失，仅计已知部分。','人民币保留原值；美元折算采用 ECB {date} 参考汇率，非交易汇率。'],
  'zh-TW':['來源未提供可計價 token','供應商未知','模型未知','渠道或幣種不明','沒有適用的模型價目','上下文級距未知','token 資料異常','金額超出計算範圍','未知原因','部分估算：輸入拆分、輸出或價格分項缺失，僅計已知部分。','人民幣保留原值；美元換算採用 ECB {date} 參考匯率，非交易匯率。'],
  en:['No priceable tokens reported','Unknown provider','Unknown model','Ambiguous channel or currency','No applicable model rate','Unknown context tier','Invalid token data','Amount exceeds calculation range','Unknown reason','Partial estimate: input split, output or component rates are missing; only known components are priced.','Original CNY retained; USD equivalent uses ECB reference rates dated {date}, not transaction rates.'],
  ja:['課金可能な token の報告なし','提供元不明','モデル不明','経路または通貨が不明','適用できるモデル料金なし','コンテキスト区分不明','token データ異常','計算範囲を超えた金額','理由不明','部分推計：入力内訳、出力または単価が不足。既知の項目のみ計算。','元の人民元額を保持。ドル換算は ECB {date} の参考為替で、取引用ではありません。'],
  ko:['계산 가능한 token 보고 없음','제공자 알 수 없음','모델 알 수 없음','경로 또는 통화 불명확','적용 가능한 모델 요금 없음','컨텍스트 구간 알 수 없음','잘못된 token 데이터','계산 범위를 초과한 금액','이유 알 수 없음','부분 추정: 입력 구분, 출력 또는 항목 요금이 누락되어 알려진 항목만 계산합니다.','원래 CNY 금액을 유지합니다. USD 환산은 ECB {date} 참고 환율이며 거래 환율이 아닙니다.'],
  es:['Sin tokens calculables','Proveedor desconocido','Modelo desconocido','Canal o moneda ambiguos','Sin tarifa de modelo aplicable','Tramo de contexto desconocido','Tokens inválidos','Importe fuera de rango','Motivo desconocido','Estimación parcial: faltan desglose de entrada, salida o tarifas; solo se calculan componentes conocidos.','Se conserva CNY; la equivalencia USD usa tipos de referencia del BCE del {date}, no tipos de transacción.'],
  fr:['Aucun token calculable déclaré','Fournisseur inconnu','Modèle inconnu','Canal ou devise ambigu','Aucun tarif de modèle applicable','Seuil de contexte inconnu','Tokens invalides','Montant hors plage de calcul','Motif inconnu','Estimation partielle : entrée détaillée, sortie ou tarifs manquants ; seuls les éléments connus sont calculés.','CNY conservé ; conversion USD selon les taux de référence BCE du {date}, pas les taux de transaction.'],
  de:['Keine berechenbaren Tokens gemeldet','Anbieter unbekannt','Modell unbekannt','Kanal oder Währung unklar','Kein passender Modellpreis','Kontextstufe unbekannt','Ungültige Token-Daten','Betrag außerhalb des Rechenbereichs','Grund unbekannt','Teilbetrag: Eingabeaufteilung, Ausgabe oder Teilpreise fehlen; nur bekannte Anteile werden berechnet.','Original in CNY bleibt erhalten; USD-Umrechnung nach EZB-Referenzkurs vom {date}, kein Transaktionskurs.'],
  'pt-BR':['Sem tokens calculáveis informados','Provedor desconhecido','Modelo desconhecido','Canal ou moeda ambíguos','Sem tarifa de modelo aplicável','Faixa de contexto desconhecida','Tokens inválidos','Valor fora do intervalo de cálculo','Motivo desconhecido','Estimativa parcial: faltam divisão da entrada, saída ou tarifas; apenas componentes conhecidos são calculados.','CNY original preservado; equivalente USD usa taxas de referência do BCE de {date}, não taxas de transação.'],
  ru:['Нет токенов для расчёта','Поставщик неизвестен','Модель неизвестна','Канал или валюта неоднозначны','Нет подходящего тарифа модели','Уровень контекста неизвестен','Некорректные данные токенов','Сумма вне диапазона расчёта','Причина неизвестна','Частичная оценка: нет разбивки входа, выхода или тарифов; учитываются только известные части.','Исходная сумма CNY сохранена; пересчёт USD по справочным курсам ЕЦБ от {date}, не для транзакций.'],
};
export const referenceCatalogs:Record<string,Record<string,string>>=Object.fromEntries(Object.entries(phrases).map(([locale,values])=>{
  if(values.length!==keys.length) throw new Error('Incomplete reference translations: '+locale);
  if(statuses[locale].length!==statusKeys.length) throw new Error('Incomplete cost status translations: '+locale);
  return [locale,{...Object.fromEntries(keys.map((key,index)=>[key,values[index]])),
    ...Object.fromEntries(statusKeys.map((key,index)=>[key,statuses[locale][index]])),
    'cost.currentSim':titles[locale],'cost.title':titles[locale],'dashboard.modelCost':titles[locale],
    'cost.referenceShort':shortTitles[locale]??titles[locale],
    'dashboard.costCurveHint':values[0],'chart.unknownTotals':`${values[7]}: {names}`}];
}));

const compatibilityHints:Record<string,string>={
  'zh-CN':'已自动检查可识别的用量。来源版本尚未验证；支持更新后会自动复核。',
  'zh-TW':'已自動檢查可辨識的用量。來源版本尚未驗證；支援更新後會自動複核。',
  en:'Recognized usage was checked automatically. This source version is unverified; support updates will recheck it.',
  ja:'認識できる使用量は自動確認済みです。このバージョンは未検証で、対応更新後に再確認します。',
  ko:'인식 가능한 사용량은 자동으로 확인했습니다. 이 버전은 미검증 상태이며 지원 업데이트 후 다시 확인합니다.',
  es:'El uso reconocido se comprobó automáticamente. La versión no está verificada; se revisará al actualizar la compatibilidad.',
  fr:'Les usages reconnus ont été vérifiés automatiquement. Cette version reste non vérifiée et sera réexaminée après une mise à jour.',
  de:'Erkannte Nutzung wurde automatisch geprüft. Diese Version ist nicht verifiziert; ein Support-Update prüft sie erneut.',
  'pt-BR':'O uso reconhecido foi verificado automaticamente. A versão não foi validada; atualizações de suporte farão nova verificação.',
  ru:'Распознанные данные проверены автоматически. Версия не подтверждена; после обновления поддержки проверка повторится.',
};
const missingFileMessages:Record<string,[string,string]>={
  'zh-CN':['源文件已被清理或归档 {count} 个','先前采集的源文件已不在原路径，可能被移动、删除或由 Agent 清理。已采集历史仍按保留设置保存；缺失文件无法重新采集，清空数据前请保留备份。'],
  en:['{count} source files cleaned up or archived','Previously collected files no longer exist at their recorded paths. They may have been moved, deleted or cleaned up by the Agent. Collected history follows your retention settings. Missing files cannot be collected again; keep a backup before clearing data.'],
  'zh-TW':['來源檔案已清理或封存 {count} 個','先前收集的檔案已不在原路徑，可能被移動、刪除或由 Agent 清理。已收集的歷史用量仍依保留設定儲存；不存在的檔案無法重新收集，清空資料前請保留備份。'],
  ja:['整理またはアーカイブされたソースファイル：{count} 件','以前収集したファイルが元の場所にありません。移動、削除、Agent による整理などが考えられます。収集済みの履歴は保持設定に従って保存されます。見つからないファイルは再収集できないため、データ消去前にバックアップを保管してください。'],
  ko:['정리 또는 보관된 원본 파일 {count}개','이전에 수집한 파일이 원래 경로에 없습니다. 이동, 삭제 또는 Agent의 정리 때문일 수 있습니다. 수집된 기록은 보존 설정에 따라 유지됩니다. 없는 파일은 다시 수집할 수 없으므로 데이터를 지우기 전에 백업을 보관하세요.'],
  es:['{count} archivos de origen limpiados o archivados','Los archivos recopilados ya no están en sus rutas originales. Pueden haberse movido, eliminado o limpiado por el Agent. El historial recopilado se conserva según tus ajustes. Los archivos ausentes no se pueden recopilar de nuevo; guarda una copia antes de borrar los datos.'],
  fr:['{count} fichiers source nettoyés ou archivés','Les fichiers collectés ne sont plus à leur emplacement enregistré. Ils peuvent avoir été déplacés, supprimés ou nettoyés par l’Agent. L’historique suit vos paramètres de conservation. Les fichiers absents ne peuvent pas être collectés à nouveau ; gardez une sauvegarde avant d’effacer les données.'],
  de:['{count} Quelldateien bereinigt oder archiviert','Bereits erfasste Dateien fehlen am gespeicherten Pfad. Sie wurden möglicherweise verschoben, gelöscht oder vom Agent bereinigt. Der erfasste Verlauf bleibt gemäß Ihren Aufbewahrungseinstellungen erhalten. Fehlende Dateien können nicht erneut erfasst werden; bewahren Sie vor dem Löschen der Daten eine Sicherung auf.'],
  'pt-BR':['{count} arquivos de origem removidos ou arquivados','Os arquivos coletados não estão mais nos caminhos registrados. Podem ter sido movidos, excluídos ou removidos pelo Agent. O histórico segue suas configurações de retenção. Arquivos ausentes não podem ser coletados novamente; guarde um backup antes de limpar os dados.'],
  ru:['Исходные файлы очищены или архивированы: {count}','Ранее собранные файлы отсутствуют по сохранённым путям. Их могли переместить, удалить или очистить средствами Agent. Собранная история хранится согласно настройкам. Отсутствующие файлы нельзя собрать повторно; сохраните резервную копию перед очисткой данных.'],
};
for(const [locale,catalog] of Object.entries(referenceCatalogs)) {
  catalog['sources.compatHint']=compatibilityHints[locale];
  if(missingFileMessages[locale]) {
    catalog['sources.missingFiles']=missingFileMessages[locale][0];
    catalog['sources.missingFiles.hint']=missingFileMessages[locale][1];
  }
}

const knownUsageKeys=['tokens.knownBoundHint','tokens.missingRecords','tokens.partialShareHint'];
const knownUsagePhrases:Record<string,string[]>={
  'zh-CN':['≥ 表示至少已记录这些用量；缺失分项仍未知，不补零。','{count} 条用量记录未提供此项完整值。','占比按已知用量计算；≥ 为下界，完整占比未知。'],
  'zh-TW':['≥ 表示至少已記錄這些用量；缺失分項仍未知，不補零。','{count} 筆用量記錄未提供此項完整值。','占比按已知用量計算；≥ 為下界，完整占比未知。'],
  en:['≥ means at least this usage was recorded; missing components remain unknown.','{count} usage records lack a complete value for this metric.','Shares use known usage; ≥ marks a lower bound. Complete shares are unknown.'],
  ja:['≥ は記録済み使用量の下限です。未取得の内訳は不明のままです。','{count} 件の使用記録でこの項目の完全な値がありません。','割合は既知の使用量に基づきます。≥ は下限で、完全な割合は不明です。'],
  ko:['≥는 기록된 사용량의 하한입니다. 누락된 항목은 알 수 없는 상태로 유지됩니다.','사용 기록 {count}개에 이 항목의 전체 값이 없습니다.','비율은 알려진 사용량 기준입니다. ≥는 하한이며 전체 비율은 알 수 없습니다.'],
  es:['≥ indica el uso mínimo registrado; los componentes ausentes siguen siendo desconocidos.','{count} registros de uso no tienen un valor completo para esta métrica.','Proporciones sobre el uso conocido; ≥ indica un límite inferior. Las proporciones completas son desconocidas.'],
  fr:['≥ indique le minimum enregistré ; les composantes absentes restent inconnues.','{count} relevés ne fournissent pas de valeur complète pour cette mesure.','Parts calculées sur l’usage connu ; ≥ indique une borne inférieure. Les parts complètes sont inconnues.'],
  de:['≥ bezeichnet mindestens die erfasste Nutzung; fehlende Bestandteile bleiben unbekannt.','{count} Nutzungsdatensätze enthalten keinen vollständigen Wert für diese Kennzahl.','Anteile basieren auf bekannter Nutzung; ≥ markiert eine Untergrenze. Vollständige Anteile sind unbekannt.'],
  'pt-BR':['≥ indica o uso mínimo registrado; componentes ausentes continuam desconhecidos.','{count} registros de uso não têm um valor completo para esta métrica.','Proporções sobre o uso conhecido; ≥ indica um limite inferior. As proporções completas são desconhecidas.'],
  ru:['≥ означает минимум учтённого использования; отсутствующие компоненты остаются неизвестными.','В {count} записях нет полного значения этого показателя.','Доли рассчитаны по известным данным; ≥ означает нижнюю границу. Полные доли неизвестны.'],
};
for(const [locale,catalog] of Object.entries(referenceCatalogs)) {
  knownUsageKeys.forEach((key,index)=>catalog[key]=knownUsagePhrases[locale][index]);
}

const repairKeys=['sources.notFound','sources.otelHint','tokens.observedTotalHint'];
const repairPhrases:Record<string,string[]>={
  'zh-CN':['本机来源已不在，保留历史','读取本机遥测文件。统计同一会话、同一天的 Copilot 用量时，优先使用已核验且匹配的遥测导出数据，避免与会话记录中的用量重复计算。','已观测输入＋输出的下界；原生 Copilot 输入可能仅覆盖末次调用，不代表完整总量。'],
  'zh-TW':['本機來源已不存在，保留歷史','讀取本機遙測檔案。統計同一工作階段、同一天的 Copilot 用量時，優先使用已核驗且相符的遙測匯出資料，避免與工作階段記錄中的用量重複計算。','已觀測輸入＋輸出的下界；原生 Copilot 輸入可能僅涵蓋末次呼叫，不代表完整總量。'],
  en:['Local source missing; history retained','Reads local telemetry files. Copilot usage for the same session and day uses verified, matching telemetry exports when available, avoiding duplicate counts from session records.','Lower bound from observed input + output. Native Copilot input may cover only the last call, not the complete turn.'],
  ja:['ローカルソースなし・履歴保持','ローカルのテレメトリーファイルを読み取ります。同じセッション・同じ日の Copilot 使用量には、検証済みで一致するエクスポートデータを優先し、セッション記録との重複集計を防ぎます。','観測済み入力＋出力の下限。Copilot の入力は最後の呼び出しのみの場合があり、完全な合計ではありません。'],
  ko:['로컬 소스 없음 · 기록 유지','로컬 원격 측정 파일을 읽습니다. 같은 세션과 날짜의 Copilot 사용량은 검증되고 일치하는 내보내기 데이터를 우선 사용하여 세션 기록과 중복 집계되지 않도록 합니다.','관측된 입력 + 출력의 하한입니다. Copilot 입력은 마지막 호출만 포함할 수 있으며 전체 합계가 아닙니다.'],
  es:['Fuente local ausente; historial conservado','Lee archivos de telemetría local. Para el uso de Copilot de la misma sesión y día, prioriza las exportaciones verificadas y coincidentes, evitando contar también el uso de los registros de sesión.','Límite inferior de entrada + salida observadas. Copilot puede registrar solo la entrada de la última llamada, no el turno completo.'],
  fr:['Source locale absente ; historique conservé','Lit les fichiers de télémétrie locaux. Pour une même session et un même jour, les exports Copilot vérifiés et correspondants sont prioritaires, afin de ne pas compter aussi les usages des journaux de session.','Borne inférieure : entrée + sortie observées. L’entrée Copilot peut couvrir uniquement le dernier appel, pas le tour complet.'],
  de:['Lokale Quelle fehlt; Verlauf bleibt erhalten','Liest lokale Telemetriedateien. Für dieselbe Copilot-Sitzung am selben Tag haben geprüfte, passende Exporte Vorrang, damit die Nutzung aus Sitzungsaufzeichnungen nicht doppelt gezählt wird.','Untergrenze aus beobachteter Eingabe + Ausgabe. Die Copilot-Eingabe kann nur den letzten Aufruf statt der gesamten Runde umfassen.'],
  'pt-BR':['Fonte local ausente; histórico mantido','Lê arquivos de telemetria local. Para o uso do Copilot na mesma sessão e no mesmo dia, prioriza exportações verificadas e correspondentes, evitando contar também o uso dos registros da sessão.','Limite inferior de entrada + saída observadas. A entrada Copilot pode cobrir apenas a última chamada, não o turno completo.'],
  ru:['Локальный источник отсутствует; история сохранена','Читает локальные файлы телеметрии. Для использования Copilot в одном сеансе за один день приоритет имеют проверенные совпадающие экспорты, чтобы не учитывать повторно данные из записей сеанса.','Нижняя граница: наблюдаемый ввод + вывод. Ввод Copilot может охватывать только последний вызов, а не весь ход.'],
};
for(const [locale,catalog] of Object.entries(referenceCatalogs)) {
  repairKeys.forEach((key,index)=>catalog[key]=repairPhrases[locale][index]);
}
const ambiguousModels:Record<string,string>={
  'zh-CN':'无法确定唯一的参考型号，需核对','zh-TW':'無法確定唯一的參考型號，需核對',en:'A unique reference model cannot be determined',
  ja:'参照モデルを一意に特定できません',ko:'참조 모델을 하나로 확인할 수 없습니다',es:'No se puede determinar un modelo de referencia único',
  fr:'Impossible de déterminer un modèle de référence unique',de:'Kein eindeutiges Referenzmodell bestimmbar',
  'pt-BR':'Não é possível determinar um único modelo de referência',ru:'Невозможно однозначно определить эталонную модель',
};
for(const [locale,catalog] of Object.entries(referenceCatalogs)) catalog['cost.reason.model_ambiguous']=ambiguousModels[locale];

const compactChartPhrases:Record<string,[string,string]>={
  'zh-CN':['≥ 已观测下界','覆盖与计价说明'],'zh-TW':['≥ 已觀測下界','涵蓋與計價說明'],
  en:['≥ Observed lower bound','Coverage and pricing details'],ja:['≥ 観測済み下限','集計範囲と料金の詳細'],
  ko:['≥ 관측된 하한','집계 범위 및 요금 설명'],es:['≥ Límite inferior observado','Cobertura y precios'],
  fr:['≥ Borne inférieure observée','Couverture et tarifs'],de:['≥ Beobachtete Untergrenze','Abdeckung und Preisdetails'],
  'pt-BR':['≥ Limite inferior observado','Cobertura e preços'],ru:['≥ Наблюдаемая нижняя граница','Охват и расчёт стоимости'],
};
for(const [locale,catalog] of Object.entries(referenceCatalogs)) {
  [catalog['tokens.lowerBound'],catalog['cost.coverageDetails']]=compactChartPhrases[locale];
}

const archiveCosts:Record<string,[string,string,string,string]>={
  'zh-CN':['含封存汇总；缺失分项保持未知，逐次档位缺失时显示费用区间。周/月归档不分摊到每日曲线。','含 {count} 条封存记录','上下文档位未知，显示已计价部分的上下界','价格依据'],
  'zh-TW':['含封存彙總；缺失分項維持未知，逐次級距缺失時顯示費用區間。週/月歸檔不分攤至每日曲線。','含 {count} 條封存記錄','上下文級距未知，顯示已計價部分的上下界','價格依據'],
  en:['Includes archives; missing components stay unknown. Unknown request tiers produce a price range. Weekly/monthly archives are not spread over daily curves.','Includes {count} archived records','Unknown context tiers: bounds for priced components','Price basis'],
  ja:['アーカイブ集計を含みます。不明な項目は不明のまま、呼び出し区分が不明なら金額範囲を表示します。週・月集計は日別曲線に配分しません。','保存済み記録 {count} 件を含む','コンテキスト区分不明：計算済み項目の上下限','料金の根拠'],
  ko:['보관 집계를 포함합니다. 누락 항목은 미상이며 요청 구간이 없으면 비용 범위를 표시합니다. 주·월 집계는 일별 곡선에 배분하지 않습니다.','보관 기록 {count}개 포함','컨텍스트 구간 미상: 계산된 항목의 상·하한','가격 근거'],
  es:['Incluye archivos; los componentes ausentes siguen desconocidos. Los tramos desconocidos generan un intervalo. Los archivos semanales/mensuales no se reparten por día.','Incluye {count} registros archivados','Tramos desconocidos: límites de los componentes calculados','Base del precio'],
  fr:['Archives incluses ; les composantes absentes restent inconnues. Les seuils inconnus donnent une fourchette. Les archives hebdomadaires/mensuelles ne sont pas réparties par jour.','Inclut {count} enregistrements archivés','Seuils inconnus : bornes des composantes chiffrées','Base tarifaire'],
  de:['Archive enthalten; fehlende Bestandteile bleiben unbekannt. Unbekannte Kontextstufen ergeben eine Preisspanne. Wochen-/Monatsarchive werden nicht auf Tage verteilt.','Enthält {count} archivierte Einträge','Unbekannte Kontextstufen: Grenzen der berechneten Anteile','Preisgrundlage'],
  'pt-BR':['Inclui arquivos; componentes ausentes permanecem desconhecidos. Faixas desconhecidas geram um intervalo. Arquivos semanais/mensais não são distribuídos por dia.','Inclui {count} registros arquivados','Faixas desconhecidas: limites dos componentes calculados','Base do preço'],
  ru:['Включены архивы; отсутствующие компоненты остаются неизвестными. Неизвестные пороги дают диапазон цены. Недельные/месячные архивы не распределяются по дням.','Включено архивных записей: {count}','Пороги неизвестны: границы рассчитанных компонентов','Основание цены'],
};
for(const [locale,catalog] of Object.entries(referenceCatalogs)) {
  [catalog['cost.detailLimited'],catalog['cost.aggregateCount'],catalog['cost.tierRange'],catalog['cost.priceBasis']]=archiveCosts[locale];
}
const upperBounds:Record<string,string>={'zh-CN':'上界','zh-TW':'上界',en:'Upper bound',ja:'上限',ko:'상한',es:'Límite superior',fr:'Borne supérieure',de:'Obergrenze','pt-BR':'Limite superior',ru:'Верхняя граница'};
for(const [locale,catalog] of Object.entries(referenceCatalogs)) catalog['cost.upperBound']=upperBounds[locale];

const substitutePrices:Record<string,[string,string]>={
  'zh-CN':['部分模型采用参考价格','缺少本型号价目，按 {models} 替代参考'],
  'zh-TW':['部分模型採用參考價格','缺少本型號價目，按 {models} 替代參考'],
  en:['Some models use reference prices','Model rate unavailable; using {models} as a substitute reference'],
  ja:['一部のモデルは参考価格を使用','このモデルの料金がないため、{models} の料金を参考に使用'],
  ko:['일부 모델은 참고 가격 사용','모델 요금 없음: {models} 요금을 대체 참고로 사용'],
  es:['Algunos modelos usan precios de referencia','Sin tarifa del modelo; se usa {models} como referencia sustituta'],
  fr:['Certains modèles utilisent des tarifs de référence','Tarif du modèle indisponible ; référence de substitution : {models}'],
  de:['Einige Modelle verwenden Referenzpreise','Modellpreis fehlt; {models} dient als Ersatzreferenz'],
  'pt-BR':['Alguns modelos usam preços de referência','Sem tarifa do modelo; usando {models} como referência substituta'],
  ru:['Для некоторых моделей используются справочные цены','Тариф модели отсутствует; используется справочный тариф {models}'],
};
for(const [locale,catalog] of Object.entries(referenceCatalogs)) {
  [catalog['cost.substituteSummary'],catalog['cost.substituteHint']]=substitutePrices[locale];
}

const apiLimits:Record<string,[string,string,string,string,string]>={
  'zh-CN':['API 上下文窗口 {count} token','最大输出 {count} token','默认输出上限 {count} token','官方文档','核验于 {date}'],
  'zh-TW':['API 上下文視窗 {count} token','最大輸出 {count} token','預設輸出上限 {count} token','官方文件','查核於 {date}'],
  en:['API context window · {count} tokens','Maximum output · {count} tokens','Default output limit · {count} tokens','Official documentation','Verified {date}'],
  ja:['API コンテキストウィンドウ {count} トークン','最大出力 {count} トークン','既定の出力上限 {count} トークン','公式ドキュメント','確認日 {date}'],
  ko:['API 컨텍스트 창 {count}토큰','최대 출력 {count}토큰','기본 출력 한도 {count}토큰','공식 문서','확인일 {date}'],
  es:['Ventana de contexto de la API · {count} tokens','Salida máxima · {count} tokens','Límite de salida predeterminado · {count} tokens','Documentación oficial','Verificado el {date}'],
  fr:['Fenêtre de contexte de l’API · {count} tokens','Sortie maximale · {count} tokens','Limite de sortie par défaut · {count} tokens','Documentation officielle','Vérifié le {date}'],
  de:['API-Kontextfenster · {count} Tokens','Maximale Ausgabe · {count} Tokens','Standardlimit für die Ausgabe · {count} Tokens','Offizielle Dokumentation','Geprüft am {date}'],
  'pt-BR':['Janela de contexto da API · {count} tokens','Saída máxima · {count} tokens','Limite de saída padrão · {count} tokens','Documentação oficial','Verificado em {date}'],
  ru:['Контекстное окно API · {count} токенов','Максимальный вывод · {count} токенов','Лимит вывода по умолчанию · {count} токенов','Официальная документация','Проверено {date}'],
};
for(const [locale,catalog] of Object.entries(referenceCatalogs)) {
  [catalog['cost.apiContext'],catalog['cost.apiMaxOutput'],catalog['cost.apiDefaultOutput'],catalog['cost.apiSource'],catalog['cost.apiVerified']]=apiLimits[locale];
}
