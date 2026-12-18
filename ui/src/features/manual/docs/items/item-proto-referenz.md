# Referenz: item_proto-Werte

Nachschlagewerk für die Spalten der `item_proto`: Typen, Flags, Boni, Values und die Zahlenwerte der Datenbank.

## Hinweis zur Quelle
Diese Zusammenstellung wurde vom Projektinhaber bereitgestellt und unverändert übernommen (zum Teil KI-Antworten, daher ohne Gewähr). Sie dient als Referenz für die Anzeige der Iteminformationen. Werte wurden nicht verändert.

## 1. Type (Hauptkategorien)
- ITEM_NONE – Kein Typ / Platzhalter
- ITEM_WEAPON – Waffen (Schwerter, Bögen, Pfeile usw.)
- ITEM_ARMOR – Rüstungen & Schmuck (Rüstung, Helm, Schild, Armband, Schuhe, Halskette, Ohrringe)
- ITEM_USE – Verbrauchsgegenstände (Tränke, Switcher, Teleportringe, Segensschriftrollen)
- ITEM_AUTOUSE – Automatisch genutzte Items
- ITEM_MATERIAL – Upgrade-Materialien (Upp-Items)
- ITEM_SPECIAL – Spezial-Items (Truhen, Event-Items, Items mit Quest-Trigger)
- ITEM_TOOL – Werkzeuge
- ITEM_LOTTERY – Lotterie-Items
- ITEM_ELK – Yang (Gold)
- ITEM_METIN – Geiststeine (Krieger, Durchbruch usw.)
- ITEM_CONTAINER – Behälter
- ITEM_FISH – Fische
- ITEM_ROD – Angelruten
- ITEM_RESOURCE – Erze und Kräuter
- ITEM_CAMPFIRE – Lagerfeuer
- ITEM_UNIQUE – Einzigartige Items (Ringe für die oberen 2 Slots, z. B. Exp-Ring, Diebeshandschuh)
- ITEM_SKILLBOOK – Fertigkeitsbücher (FBs)
- ITEM_QUEST – Quest-Gegenstände
- ITEM_POLYMORPH – Verwandlungskugeln
- ITEM_TREASURE_BOX – Schatztruhen (öffnen mit Schlüssel)
- ITEM_TREASURE_KEY – Schatzschlüssel
- ITEM_SKILLFORGET – Bücher des Vergessens
- ITEM_GIFTBOX – Geschenkboxen / Truhen (ohne Schlüssel öffenbar)
- ITEM_PICK – Spitzhacken
- ITEM_HAIR – Frisuren (alte Haar-Items)
- ITEM_TOTEM – Totems
- ITEM_BLEND – Taus / Tränke mit temporären Boni und Laufzeit
- ITEM_COSTUME – Kostüme (Rüstung, Frisur, Waffenskin, Schulterband, Aura)
- ITEM_DS – Drachensteine (Alchemie)
- ITEM_SPECIAL_DS – Spezial-Drachensteine (z. B. Zeit-Elixiere)
- ITEM_EXTRACT – Extraktions-Items (Drachenzange, Zeit-Extraktor)
- ITEM_SECONDARY_COIN – Zweitwährung (z. B. Gaya)
- ITEM_RING – Ringe (für die neuen Ring-Slots im Inventar, z. B. Halbmondring)
- ITEM_BELT – Gürtel
- ITEM_PET – Pets (Begleiter-System)
- ITEM_MEDIUM – Projektions-Items (Verwandlungs-Scheine)
- ITEM_GACHA – Gacha-Truhen (Truhen mit mehrfacher Öffnung)
- ITEM_SOUL – Seelensystem (Traum- und Himmelsseele)

## 2. SubType (Unterkategorien)
- Für ITEM_WEAPON: WEAPON_SWORD (Einhand), WEAPON_DAGGER (Dolch), WEAPON_BOW (Bogen), WEAPON_TWO_HANDED (Zweihand), WEAPON_BELL (Glocke), WEAPON_FAN (Fächer), WEAPON_ARROW (Pfeile), WEAPON_MOUNT_SPEAR (Reittier-Lanze), WEAPON_CLAW (Krallen / Lykaner), WEAPON_QUIVER (Pfeilköcher).
- Für ITEM_ARMOR: ARMOR_BODY (Rüstung), ARMOR_HEAD (Helm), ARMOR_SHIELD (Schild), ARMOR_WRIST (Armband), ARMOR_FOOTS (Schuhe), ARMOR_NECK (Halskette), ARMOR_EAR (Ohrringe), ARMOR_PENDANT (Talismane), ARMOR_GLOVE (Handschuhe).
- Für ITEM_COSTUME: COSTUME_BODY (Kostüm-Rüstung), COSTUME_HAIR (Kostüm-Frisur), COSTUME_MOUNT (Reittier-Siegel), COSTUME_ACCE (Schulterband), COSTUME_WEAPON (Waffenskin), COSTUME_AURA (Auragewand).
- Für ITEM_USE (Auswahl der wichtigsten): USE_POTION (Trank), USE_TALISMAN (Teleport), USE_TUNING (Segensschriftrolle / Magisches Metall), USE_MOVE (Gegenstand verzaubern / Switcher), USE_ADD (Gegenstand verstärken / Hinzufügen), USE_CLEAN_SOCKET (Steine entfernen), USE_CHANGE_ATTRIBUTE (Boni ändern), USE_ADD_ATTRIBUTE (Bonus hinzufügen), USE_ADD_ATTRIBUTE2 (5. Bonus / Segenskugel), USE_CHANGE_COSTUME_ATTR (Kostüm-Boni ändern), USE_RESET_COSTUME_ATTR (Kostüm-Boni zurücksetzen), USE_PUT_INTO_BELT_SOCKET (Gürtelfassung), USE_PUT_INTO_ACCESSORY_SOCKET (Schmuckfassung / Erz), USE_TIME_CHARGE_PER / USE_TIME_CHARGE_FIX (Zeitaufladung).
- Für ITEM_DS (Drachensteine): DS_SLOT1 (Diamant), DS_SLOT2 (Rubin), DS_SLOT3 (Jade), DS_SLOT4 (Saphir), DS_SLOT5 (Granat), DS_SLOT6 (Onyx).

## 3. AntiFlags (Einschränkungen)
Mehrere Werte werden mit einem senkrechten Strich getrennt (z. B. ANTI_DROP | ANTI_SELL).
- Klassen-Einschränkungen: ANTI_MUSA (nicht für Krieger), ANTI_ASSASSIN (nicht für Ninja), ANTI_SURA (nicht für Sura), ANTI_MUDANG (nicht für Schamane), ANTI_WOLFMAN (nicht für Lykaner).
- Geschlecht: ANTI_FEMALE (nicht für weiblich), ANTI_MALE (nicht für männlich).
- Reich: ANTI_EMPIRE_A (nicht Shinsoo/Rot), ANTI_EMPIRE_B (nicht Chunjo/Gelb), ANTI_EMPIRE_C (nicht Jinno/Blau).
- Aktionen: ANTI_DROP (nicht droppbar), ANTI_SELL (nicht beim NPC verkaufbar), ANTI_GIVE (nicht handelbar), ANTI_PKDROP (wird bei negativem Rang nicht gedroppt), ANTI_STACK (nicht stapelbar), ANTI_MYSHOP (nicht im eigenen Laden verkaufbar), ANTI_SAFEBOX (nicht ins Lager legbar), ANTI_DESTROY (nicht zerstörbar), ANTI_BIND (nicht seelengebunden machbar), ANTI_PETFEED (nicht als Pet-Futter nutzbar), ANTI_CHANGELOOK (nicht projizierbar), ANTI_REINFORCE (keine Boni hinzufügbar), ANTI_ENCHANT (nicht switchbar), ANTI_ENERGY (nicht für Energiesplitter nutzbar), ANTI_MAIL (nicht per Postfach verschickbar).

## 4. Flags (Spezialeigenschaften)
- ITEM_TUNABLE – Kann beim Schmied / mit Schriftrollen verbessert werden
- ITEM_SAVE – Speichert Zustand
- ITEM_STACKABLE – Stapelbar (bis Max-Stack)
- COUNT_PER_1GOLD – Preis gilt pro Stück im Stapel
- ITEM_SLOW_QUERY – Verzögerte Datenbankabfrage
- ITEM_UNIQUE – Einzigartiges Item
- ITEM_MAKECOUNT – Erzeugt bestimmte Anzahl
- ITEM_IRREMOVABLE – Kann nicht gelöscht/entfernt werden
- CONFIRM_WHEN_USE – Sicherheitsabfrage beim Benutzen
- QUEST_USE – Löst beim Rechtsklick eine Quest aus
- QUEST_USE_MULTIPLE – Löst bei jedem Item im Stapel eine Quest aus
- QUEST_GIVE – Quest-Trigger bei Übergabe
- ITEM_QUEST – Als Quest-Item markiert
- LOG – Schreibt Aktionen in die Server-Logs
- STACKABLE – Alternativer Stack-Flag
- SLOW_QUERY – Alternativer Query-Flag
- REFINEABLE – Veredelbar
- IRREMOVABLE – Nicht entfernbar
- ITEM_APPLICABLE – Anwendbar

## 5. WearFlags (Ausrüstungs-Slots)
- WEAR_BODY – Rüstung
- WEAR_HEAD – Helm
- WEAR_FOOTS – Schuhe
- WEAR_WRIST – Armband
- WEAR_WEAPON – Waffe
- WEAR_NECK – Halskette
- WEAR_EAR – Ohrringe
- WEAR_UNIQUE – Spezial-Slot (Oben links/rechts)
- WEAR_SHIELD – Schild
- WEAR_ARROW – Pfeil / Köcher
- WEAR_HAIR – Frisur
- WEAR_ABILITY – Spezialfähigkeit
- WEAR_COSTUME_BODY – Kostüm-Slot
- WEAR_COSTUME_HAIR – Kostüm-Frisur-Slot
- WEAR_COSTUME_MOUNT – Reittier-Slot
- WEAR_COSTUME_ACCE – Schulterband-Slot
- WEAR_COSTUME_WEAPON – Waffenskin-Slot
- WEAR_RING1 / WEAR_RING2 – Ring-Slots
- WEAR_BELT – Gürtel-Slot
- WEAR_PENDANT – Talisman-Slot
- WEAR_GLOVE – Handschuh-Slot

## 6. ImmuneFlags (Immunitäten)
- PARA – Lähmung
- CURSE – Fluch
- STUN – Ohnmacht
- SLEEP – Schlaf
- SLOW – Verlangsamung
- POISON – Gift
- TERROR – Furcht

## 7. LimitType0 / LimitType1 (Voraussetzungen)
- LIMIT_NONE – Keine Voraussetzung
- LIMIT_LEVEL – Mindestlevel (Wert = Level)
- LIMIT_STR / LIMIT_DEX / LIMIT_INT / LIMIT_CON – Mindest-Statuspunkte
- LIMIT_REAL_TIME – Echtzeit-Ablauf (läuft auch offline ab; Wert = Sekunden)
- LIMIT_REAL_TIME_START_FIRST_USE – Echtzeit-Ablauf ab der ersten Benutzung (Wert = Sekunden)
- LIMIT_TIMER_BASED_ON_WEAR – Läuft nur ab, während das Item angelegt ist (Wert = Sekunden)
- LIMIT_NEWWORLD_LEVEL – Mindest-Championlevel (Yohara)

## 8. ApplyType0 bis ApplyType3 (Feste Boni)
- Basis-Status & Regeneration: APPLY_MAX_HP (Max. TP), APPLY_MAX_SP (Max. MP); APPLY_CON (Vitalität), APPLY_INT (Intelligenz), APPLY_STR (Stärke), APPLY_DEX (Beweglichkeit); APPLY_ATT_SPEED (Angriffsgeschwindigkeit), APPLY_MOV_SPEED (Bewegungsgeschwindigkeit), APPLY_CAST_SPEED (Zaubergeschwindigkeit); APPLY_HP_REGEN (TP-Regeneration), APPLY_SP_REGEN (MP-Regeneration)
- Offensiv-Boni: APPLY_ATT_GRADE_BONUS (Angriffswert), APPLY_MAGIC_ATT_GRADE (Magischer Angriffswert); APPLY_NORMAL_HIT_DAMAGE_BONUS (Durchschnittsschaden / DSS), APPLY_SKILL_DAMAGE_BONUS (Fertigkeitsschaden / FKS); APPLY_CRITICAL_PCT (Kritischer Treffer), APPLY_PENETRATE_PCT (Durchbohrender Treffer); APPLY_POISON_PCT (Vergiftungschance), APPLY_STUN_PCT (Ohnmachtschance), APPLY_SLOW_PCT (Verlangsamungschance), APPLY_BLEEDING_PCT (Blutungsangriff); APPLY_ATTBONUS_HUMAN (Stark gegen Halbmenschen); APPLY_ATTBONUS_ANIMAL (Tiere), APPLY_ATTBONUS_ORC (Orks), APPLY_ATTBONUS_MILGYO (Esoterische), APPLY_ATTBONUS_UNDEAD (Untote), APPLY_ATTBONUS_DEVIL (Teufel); APPLY_ATTBONUS_MONSTER (Stark gegen Monster), APPLY_ATTBONUS_METIN (Stark gegen Metinsteine), APPLY_ATTBONUS_BOSS (Stark gegen Bosse); APPLY_ATTBONUS_WARRIOR / ASSASSIN / SURA / SHAMAN / WOLFMAN (Stark gegen jeweilige Klasse)
- Defensiv-Boni: APPLY_DEF_GRADE_BONUS (Verteidigung), APPLY_MAGIC_DEF_GRADE (Magieverteidigung); APPLY_NORMAL_HIT_DEFEND_BONUS (DSS-Widerstand), APPLY_SKILL_DEFEND_BONUS (FKS-Widerstand); APPLY_BLOCK (Nahkampf-Angriff abblocken), APPLY_DODGE (Pfeilangriff ausweichen); APPLY_RESIST_SWORD (Schwertverteidigung), APPLY_RESIST_TWOHAND (Zweihand), APPLY_RESIST_DAGGER (Dolch), APPLY_RESIST_BELL (Glocke), APPLY_RESIST_FAN (Fächer), APPLY_RESIST_BOW (Pfeilwiderstand), APPLY_RESIST_CLAW (Krallenwiderstand); APPLY_RESIST_FIRE (Feuerwiderstand), APPLY_RESIST_ELEC (Blitzwiderstand), APPLY_RESIST_MAGIC (Magiewiderstand), APPLY_RESIST_WIND (Windwiderstand), APPLY_RESIST_ICE (Eiswiderstand), APPLY_RESIST_EARTH (Erdwiderstand), APPLY_RESIST_DARK (Widerstand gegen Dunkelheit); APPLY_RESIST_WARRIOR / ASSASSIN / SURA / SHAMAN / WOLFMAN (Abwehrchance gegen jeweilige Klasse); APPLY_ANTI_CRITICAL_PCT (Widerstand gegen Krit), APPLY_ANTI_PENETRATE_PCT (Widerstand gegen DB)
- Utility & Elementar (Yohara / Talismane): APPLY_STEAL_HP (Schaden wird von TP absorbiert), APPLY_STEAL_SP (MP-Absorption); APPLY_EXP_DOUBLE_BONUS (Chance auf EXP-Bonus), APPLY_GOLD_DOUBLE_BONUS (Doppelt Yang), APPLY_ITEM_DROP_BONUS (Doppelt Items); APPLY_ENCHANT_ELEC (Kraft der Blitze), APPLY_ENCHANT_FIRE (Kraft des Feuers), APPLY_ENCHANT_ICE (Kraft des Eises), APPLY_ENCHANT_WIND (Kraft des Windes), APPLY_ENCHANT_EARTH (Kraft der Erde), APPLY_ENCHANT_DARK (Kraft der Dunkelheit); APPLY_SUNGMA_STR / HP / MOVE / IMMUNE (SungMa-Wille Werte)

## 9. Value0 bis Value11 (Wichtigste Item-Typen)
Die Value-Spalten steuern die Kernmechanik des jeweiligen Type:
- Waffen (ITEM_WEAPON): Value1: Magischer Angriffswert (Min); Value2: Magischer Angriffswert (Max); Value3: Physischer Angriffswert (Min); Value4: Physischer Angriffswert (Max); Value5: Bonus-Angriffswert (wird auf Min & Max addiert, z. B. für Upgrade-Stufen +1 bis +9)
- Rüstungen (ITEM_ARMOR / ARMOR_BODY): Value1: Basis-Verteidigung; Value3: ShapeIndex (verknüpft die Rüstung mit der 3D-Textur in der .msm-Datei); Value5: Bonus-Verteidigung (für Upgrade-Stufen +1 bis +9)
- Schmuck, Helme & Schilde (ITEM_ARMOR): Value1: Basis-Verteidigung (bei Helm/Schild); Value5: Bonus-Verteidigung (bei Helm/Schild)
- Tränke (USE_POTION): Value0: Menge der regenerierten TP; Value1: Menge der regenerierten MP
- Schulterbänder (COSTUME_ACCE): Value0: Aufnahmegrad in Prozent (z. B. 19 oder 25)
- Gürtel (ITEM_BELT): Value0: Anzahl der freigeschalteten Trank-Slots im Gürtel-Inventar
- Taus / Blends (ITEM_BLEND): Value0: ApplyType-ID des Bonus; Value1: Stärke des Bonus; Value2: Laufzeit in Sekunden

## 10. Zahlenwerte: ApplyType (Boni-IDs)
In der MySQL-Datenbank stehen statt der englischen Text-Namen reine Zahlen (IDs oder Bitflags). Die item_proto.txt nutzt die Textnamen und wird vom Server beim Start in diese Zahlen übersetzt.
- 0 = Kein Bonus (APPLY_NONE)
- 1 = Max. TP (APPLY_MAX_HP)
- 2 = Max. MP (APPLY_MAX_SP)
- 3 = Vitalität (APPLY_CON)
- 4 = Intelligenz (APPLY_INT)
- 5 = Stärke (APPLY_STR)
- 6 = Beweglichkeit (APPLY_DEX)
- 7 = Angriffsgeschwindigkeit (APPLY_ATT_SPEED)
- 8 = Bewegungsgeschwindigkeit (APPLY_MOV_SPEED)
- 9 = Zaubergeschwindigkeit (APPLY_CAST_SPEED)
- 10 = TP-Regeneration (APPLY_HP_REGEN)
- 11 = MP-Regeneration (APPLY_SP_REGEN)
- 12 = Vergiftungschance (APPLY_POISON_PCT)
- 13 = Ohnmachtschance (APPLY_STUN_PCT)
- 14 = Verlangsamungschance (APPLY_SLOW_PCT)
- 15 = Kritischer Treffer (APPLY_CRITICAL_PCT)
- 16 = Durchbohrender Treffer (APPLY_PENETRATE_PCT)
- 17 = Stark gegen Halbmenschen (APPLY_ATTBONUS_HUMAN)
- 18 = Stark gegen Tiere (APPLY_ATTBONUS_ANIMAL)
- 19 = Stark gegen Orks (APPLY_ATTBONUS_ORC)
- 20 = Stark gegen Esoterische (APPLY_ATTBONUS_MILGYO)
- 21 = Stark gegen Untote (APPLY_ATTBONUS_UNDEAD)
- 22 = Stark gegen Teufel (APPLY_ATTBONUS_DEVIL)
- 23 = Schaden wird von TP absorbiert (APPLY_STEAL_HP)
- 24 = Schaden wird von MP absorbiert (APPLY_STEAL_SP)
- 27 = Nahkampf-Angriff abblocken (APPLY_BLOCK)
- 28 = Pfeilangriff ausweichen (APPLY_DODGE)
- 29 = Schwertverteidigung (APPLY_RESIST_SWORD)
- 30 = Zweihandverteidigung (APPLY_RESIST_TWOHAND)
- 31 = Dolchverteidigung (APPLY_RESIST_DAGGER)
- 32 = Glockenverteidigung (APPLY_RESIST_BELL)
- 33 = Fächerverteidigung (APPLY_RESIST_FAN)
- 34 = Pfeilwiderstand (APPLY_RESIST_BOW)
- 35 = Feuerwiderstand (APPLY_RESIST_FIRE)
- 36 = Blitzwiderstand (APPLY_RESIST_ELEC)
- 37 = Magiewiderstand (APPLY_RESIST_MAGIC)
- 38 = Windwiderstand (APPLY_RESIST_WIND)
- 39 = Nahkampftreffer reflektieren (APPLY_REFLECT_MELEE)
- 41 = Giftwiderstand (APPLY_POISON_REDUCE)
- 43 = Chance auf EXP-Bonus (APPLY_EXP_DOUBLE_BONUS)
- 44 = Chance auf doppelt Yang (APPLY_GOLD_DOUBLE_BONUS)
- 45 = Chance auf doppelt Items (APPLY_ITEM_DROP_BONUS)
- 48 = Immun gegen Ohnmacht (APPLY_IMMUNE_STUN)
- 49 = Immun gegen Verlangsamung (APPLY_IMMUNE_SLOW)
- 53 = Angriffswert (APPLY_ATT_GRADE_BONUS)
- 54 = Verteidigung (APPLY_DEF_GRADE_BONUS)
- 55 = Magischer Angriffswert (APPLY_MAGIC_ATT_GRADE)
- 56 = Magieverteidigung (APPLY_MAGIC_DEF_GRADE)
- 59 = Stark gegen Krieger (APPLY_ATTBONUS_WARRIOR)
- 60 = Stark gegen Ninja (APPLY_ATTBONUS_ASSASSIN)
- 61 = Stark gegen Sura (APPLY_ATTBONUS_SURA)
- 62 = Stark gegen Schamanen (APPLY_ATTBONUS_SHAMAN)
- 63 = Stark gegen Monster (APPLY_ATTBONUS_MONSTER)
- 71 = Fertigkeitsschaden / FKS (APPLY_SKILL_DAMAGE_BONUS)
- 72 = Durchschnittsschaden / DSS (APPLY_NORMAL_HIT_DAMAGE_BONUS)
- 73 = FKS-Widerstand (APPLY_SKILL_DEFEND_BONUS)
- 74 = DSS-Widerstand (APPLY_NORMAL_HIT_DEFEND_BONUS)
- 78 = Abwehrchance gegen Krieger (APPLY_RESIST_WARRIOR)
- 79 = Abwehrchance gegen Ninja (APPLY_RESIST_ASSASSIN)
- 80 = Abwehrchance gegen Sura (APPLY_RESIST_SURA)
- 81 = Abwehrchance gegen Schamanen (APPLY_RESIST_SHAMAN)
- 95 = Blutungsangriff (APPLY_BLEEDING_PCT)
- 97 = Stark gegen Lykaner (APPLY_ATTBONUS_WOLFMAN)
- 98 = Abwehrchance gegen Lykaner (APPLY_RESIST_WOLFMAN)
- 99 = Krallenwiderstand (APPLY_RESIST_CLAW)

## 11. Zahlenwerte: Type und SubType
Type und SubType werden intern von 0 an hochgezählt.
- Type = 1 (ITEM_WEAPON): SubType 0 = Schwert, 1 = Dolch, 2 = Bogen, 3 = Zweihand, 4 = Glocke, 5 = Fächer, 6 = Pfeil, 8 = Kralle.
- Type = 2 (ITEM_ARMOR): SubType 0 = Rüstung, 1 = Helm, 2 = Schild, 3 = Armband, 4 = Schuhe, 5 = Halskette, 6 = Ohrringe, 7 = Talisman.
- Type = 3 (ITEM_USE): SubType 0 = Trank, 10 = Item mit fester Laufzeit, 18 = Gegenstand verzaubern (Switcher), 19 = Gegenstand verstärken.
- Type = 5 (ITEM_MATERIAL): Upgrade-Material (Upp-Item).
- Type = 10 (ITEM_METIN): Geiststein.
- Type = 16 (ITEM_UNIQUE): Spezial-Ring (oben links/rechts).
- Type = 17 (ITEM_SKILLBOOK): Fertigkeitsbuch.
- Type = 23 (ITEM_GIFTBOX): Truhe (ohne Schlüssel).
- Type = 28 (ITEM_COSTUME): SubType 0 = Kostüm, 1 = Frisur, 2 = Reittier, 3 = Schulterband, 4 = Waffenskin.

## 12. Zahlenwerte: LimitType
- 0 = Keine (LIMIT_NONE)
- 1 = Mindestlevel (LIMIT_LEVEL)
- 7 = Echtzeit-Ablauf in Sekunden (LIMIT_REAL_TIME)
- 8 = Ablauf in Sekunden ab erster Benutzung (LIMIT_REAL_TIME_START_FIRST_USE)
- 9 = Ablauf nur während es getragen wird (LIMIT_TIMER_BASED_ON_WEAR)

## 13. Bitflags (Zweierpotenzen)
Bei AntiFlags, Flags, WearFlags und ImmuneFlags wird verdoppelt (1, 2, 4, 8, 16, 32, 64 ...), damit sich mehrere Eigenschaften durch Zusammenrechnen in einer Zahl speichern lassen.
- AntiFlags: 1 = ANTI_FEMALE (Nicht für Frauen); 2 = ANTI_MALE (Nicht für Männer); 4 = ANTI_MUSA (Nicht für Krieger); 8 = ANTI_ASSASSIN (Nicht für Ninja); 16 = ANTI_SURA (Nicht für Sura); 32 = ANTI_MUDANG (Nicht für Schamane); 128 = ANTI_DROP (Nicht droppbar); 256 = ANTI_SELL (Nicht verkaufbar); 512 = ANTI_GIVE (Nicht handelbar); 8192 = ANTI_MYSHOP (Nicht im eigenen Laden); 16384 = ANTI_SAFEBOX (Nicht lagerbar)
- Rechenbeispiel: Soll ein Item nur für Krieger tragbar sein (also nicht für Ninja 8 + nicht für Sura 16 + nicht für Schamane 32), rechnet man 8 + 16 + 32 = 56. In der Datenbank steht bei AntiFlags dann die Zahl 56.
- WearFlags: 1 = WEAR_BODY (Rüstung); 2 = WEAR_HEAD (Helm); 4 = WEAR_FOOTS (Schuhe); 8 = WEAR_WRIST (Armband); 16 = WEAR_WEAPON (Waffe); 32 = WEAR_NECK (Halskette); 64 = WEAR_EAR (Ohrringe); 128 = WEAR_UNIQUE (Spezial-Slot); 256 = WEAR_SHIELD (Schild)
- Flags: 1 = ITEM_TUNABLE (Verbesserbar beim Schmied); 4 = ITEM_STACKABLE (Stapelbar); 20 = ITEM_STACKABLE + COUNT_PER_1GOLD (4 + 16)

## 14. Beispiel: Vnum 21970 (Jungheldenwaffe Level 70, Einhand-Schwert)
Zeile: 21970, Name (koreanisch kodiert, EUC-KR, daher Sonderzeichen), ITEM_WEAPON, WEAPON_SWORD, Size 2, AntiFlags ANTI_MUDANG | ANTI_DROP | ANTI_GIVE | ANTI_MYSHOP | ANTI_SAFEBOX | ANTI_WOLFMAN | ANTI_CHANGELOOK | ANTI_REINFORCE | ANTI_ENCHANT | ANTI_ENERGY | ANTI_PETFEED | ANTI_APPLY | ANTI_ACCE, Flags NONE, WearFlags WEAR_WEAPON, ImmuneFlags NONE, ShopBuyPrice 0, AlterToMagicItemPercent 15, LimitType0 LEVEL 70, LimitType1 REAL_TIME 1296000, ApplyType0 APPLY_ATT_SPEED 15, ApplyType1 APPLY_CRITICAL_PCT 9, ApplyType2 APPLY_MALL_ATTBONUS 50, ApplyType3 APPLY_NONE 0, Value0 0, Value1 90, Value2 110, Value3 46, Value4 87, Value5 77, Value6 bis Value11 0.
- Basisdaten und Slot: Type ITEM_WEAPON, SubType WEAPON_SWORD (Einhand-Schwert). Size 2 (belegt 2 Felder), WearFlags WEAR_WEAPON (Waffenslot). Flags und ImmuneFlags: NONE.
- Angriffswerte: Value5 (Upgrade-Bonus) wird auf die Grundwerte (Value1 bis Value4) addiert. Value1 = 90 (Basis-Min-Magieangriff), Value2 = 110 (Basis-Max-Magieangriff), Value3 = 46 (Basis-Min-Angriff), Value4 = 87 (Basis-Max-Angriff), Value5 = 77 (Zusatzwert).
- Angriffswert (Physisch): 46 + 77 bis 87 + 77 = 123 – 164
- Magischer Angriffswert: 90 + 77 bis 110 + 77 = 167 – 187
- Feste Boni: Angriffsgeschwindigkeit (APPLY_ATT_SPEED) +15 %; Kritischer Treffer (APPLY_CRITICAL_PCT) +9 %; Angriffswert-Bonus (APPLY_MALL_ATTBONUS) +50 % (spezieller Itemshop-/Junghelden-Multiplikator); der 4. Slot ist leer (APPLY_NONE).
- Voraussetzungen und Laufzeit: Mindestlevel (LEVEL 70). Laufzeit (REAL_TIME 1296000): 1.296.000 Sekunden ÷ 60 ÷ 60 ÷ 24 = 15 Tage, läuft auch offline ab.
- Handel, Schmied und Sockel: ShopBuyPrice 0 und ShopSellPrice 0 (kein Kauf- oder Verkaufswert beim NPC). RefinedVnum 0 und RefineSet 0 (nicht verbesserbar). 67AttrMaterial 0. AlterToMagicItemPercent 15. Value6 bis Value11 = 0. Specular 0. GainSocketPercent 0 (keine Sockel). AddonType 0.
- Einschränkungen: Klassen: ANTI_MUDANG und ANTI_WOLFMAN (nicht für Schamanen und Lykaner, also nur Krieger, Ninja und Sura). Handel und Lager: ANTI_DROP, ANTI_GIVE, ANTI_MYSHOP, ANTI_SAFEBOX. Systeme: ANTI_CHANGELOOK (nicht projizierbar), ANTI_REINFORCE und ANTI_ENCHANT (keine Boni hinzufügbar oder switchbar), ANTI_ENERGY, ANTI_PETFEED, ANTI_APPLY, ANTI_ACCE (nicht in ein Schulterband aufnehmbar).

# Teil 2: Liste aus dem Quellcode (item_length.h)

## Hinweis zur Quelle (Quellcode)
Diese Listen stammen aus dem Server-Quellcode (item_length.h) und wurden vom Projektinhaber bereitgestellt. Sie gelten für die Zahlenwerte in der Datenbank und wurden unverändert übernommen. Das DB-Tool nutzt sie für die Anzeige der Iteminformationen. Das DB-Tool nutzt für Flags, AntiFlags und WearFlags die Zuordnung, die an der laufenden Datenbank bewährt ist (sie weicht in einigen Bits von dieser Liste ab, zum Beispiel Flag 64 bis 512 und die Slots 128, 256, 512); fehlende Bits ergänzt es aus dieser Liste.

## Q1. type (Spalte type)
- 0 = ITEM_NONE
- 1 = ITEM_WEAPON (Waffe)
- 2 = ITEM_ARMOR (Rüstung / Schmuck / Talisman)
- 3 = ITEM_USE (Verbrauchsitem)
- 4 = ITEM_AUTOUSE
- 5 = ITEM_MATERIAL (Upp-Item)
- 6 = ITEM_SPECIAL (Spezial-Item)
- 7 = ITEM_TOOL (Werkzeug)
- 8 = ITEM_LOTTERY
- 9 = ITEM_ELK (Yang)
- 10 = ITEM_METIN (Geiststein)
- 11 = ITEM_CONTAINER
- 12 = ITEM_FISH (Fisch)
- 13 = ITEM_ROD (Angelrute)
- 14 = ITEM_RESOURCE (Erz / Perle)
- 15 = ITEM_CAMPFIRE (Lagerfeuer)
- 16 = ITEM_UNIQUE (Spezial-Ring oben)
- 17 = ITEM_SKILLBOOK (Fertigkeitsbuch)
- 18 = ITEM_QUEST (Quest-Item)
- 19 = ITEM_POLYMORPH (Verwandlungskugel)
- 20 = ITEM_TREASURE_BOX (Truhe mit Schlüssel)
- 21 = ITEM_TREASURE_KEY (Schlüssel)
- 22 = ITEM_SKILLFORGET (Buch des Vergessens)
- 23 = ITEM_GIFTBOX (Truhe ohne Schlüssel)
- 24 = ITEM_PICK (Spitzhacke)
- 25 = ITEM_HAIR (Alte Frisur)
- 26 = ITEM_TOTEM
- 27 = ITEM_BLEND (Tau)
- 28 = ITEM_COSTUME (Kostüm / Band / Waffenskin / Mount / Pet)
- 29 = ITEM_DS (Drachenstein)
- 30 = ITEM_SPECIAL_DS (Spezial-Drachenstein)
- 31 = ITEM_EXTRACT (Extraktor)
- 32 = ITEM_SECONDARY_COIN (Gaya)
- 33 = ITEM_RING (Ring-Slot)
- 34 = ITEM_BELT (Gürtel)
- 35 = ITEM_GACHA (Gacha-Truhe)

## Q2. subtype (Spalte subtype, abhängig vom type)
- Wenn type = 1 (ITEM_WEAPON): 0 = WEAPON_SWORD (Einhand); 1 = WEAPON_DAGGER (Dolch); 2 = WEAPON_BOW (Bogen); 3 = WEAPON_TWO_HANDED (Zweihand); 4 = WEAPON_BELL (Glocke); 5 = WEAPON_FAN (Fächer); 6 = WEAPON_ARROW (Pfeil); 7 = WEAPON_MOUNT_SPEAR; 8 = WEAPON_CLAW (Kralle, falls Lykaner aktiv; sonst ist 8 = Quiver und 9 = Bouquet); 9 = WEAPON_QUIVER (Pfeilköcher); 10 = WEAPON_BOUQUET (Blumenstrauß)
- Wenn type = 2 (ITEM_ARMOR): 0 = ARMOR_BODY (Rüstung); 1 = ARMOR_HEAD (Helm); 2 = ARMOR_SHIELD (Schild); 3 = ARMOR_WRIST (Armband); 4 = ARMOR_FOOTS (Schuhe); 5 = ARMOR_NECK (Halskette); 6 = ARMOR_EAR (Ohrringe); 7 = ARMOR_PENDANT (Talisman)
- Wenn type = 28 (ITEM_COSTUME): 0 = COSTUME_BODY (Kostüm-Rüstung); 1 = COSTUME_HAIR (Kostüm-Frisur); 2 = COSTUME_ACCE (Schulterband); 3 = COSTUME_WEAPON (Waffenskin); 4 = COSTUME_MOUNT (Reittier); 5 = COSTUME_PET (Pet)
- Wenn type = 3 (ITEM_USE): 0 = USE_POTION (Trank); 1 = USE_TALISMAN (Teleport); 2 = USE_TUNING (Segi / Magisches Metall); 3 = USE_MOVE; 4 = USE_TREASURE_BOX; 5 = USE_MONEYBAG; 6 = USE_BAIT (Köder); 7 = USE_ABILITY_UP; 8 = USE_AFFECT; 9 = USE_CREATE_STONE; 10 = USE_SPECIAL; 11 = USE_POTION_NODELAY; 12 = USE_CLEAR; 13 = USE_INVISIBILITY; 14 = USE_DETACHMENT (Stein-Entferner); 15 = USE_BUCKET; 16 = USE_POTION_CONTINUE (Autopott); 17 = USE_CLEAN_SOCKET; 18 = USE_CHANGE_ATTRIBUTE (Switcher); 19 = USE_ADD_ATTRIBUTE (Hinzufügen); 20 = USE_ADD_ACCESSORY_SOCKET (Diamant); 21 = USE_PUT_INTO_ACCESSORY_SOCKET (Erz); 22 = USE_ADD_ATTRIBUTE2 (Segenskugel / 5. Bonus); 23 = USE_RECIPE; 24 = USE_CHANGE_ATTRIBUTE2; 25 = USE_BIND (Seelenbindung); 26 = USE_UNBIND (Seelenlösung); 27 = USE_TIME_CHARGE_PER (Zeit-Elixier %); 28 = USE_TIME_CHARGE_FIX (Zeit-Elixier fest); 29 = USE_PUT_INTO_BELT_SOCKET; 30 = USE_PUT_INTO_RING_SOCKET; 31 = USE_RESET_COSTUME_ATTR (Kostüm-Boni zurücksetzen); 32 = USE_CHANGE_COSTUME_ATTR (Kostüm-Boni ändern); 33 = USE_FLOWER
- Wenn type = 14 (ITEM_RESOURCE): 0 = Fischgräte, 1 = Steinstück, 2 = Wasserstein, 3 = Rote Perle, 4 = Blaue Perle, 5 = Weiße Perle, 6 = Eimer, 7 = Kristall, 8 = Edelstein, 9 = Stein, 10 = Metin, 11 = Erz.
- Wenn type = 29 (ITEM_DS): 0 = Diamant, 1 = Rubin, 2 = Jade, 3 = Saphir, 4 = Granat, 5 = Onyx.
- Wenn type = 35 (ITEM_GACHA): 0 = USE_GACHA, 1 = GEM_LUCKY_BOX_GACHA, 2 = SPECIAL_LUCKY_BOX_GACHA.

## Q3. flag (Spalte flag, bei Kombination die Werte addieren)
- 1 = ITEM_FLAG_REFINEABLE (Verbesserbar beim Schmied)
- 2 = ITEM_FLAG_SAVE
- 4 = ITEM_FLAG_STACKABLE (Stapelbar)
- 8 = ITEM_FLAG_COUNT_PER_1GOLD
- 16 = ITEM_FLAG_SLOW_QUERY
- 32 = ITEM_FLAG_UNUSED01
- 64 = ITEM_FLAG_UNIQUE
- 128 = ITEM_FLAG_MAKECOUNT
- 256 = ITEM_FLAG_IRREMOVABLE
- 512 = ITEM_FLAG_CONFIRM_WHEN_USE
- 1024 = ITEM_FLAG_QUEST_USE (Quest-Trigger beim Rechtsklick)
- 2048 = ITEM_FLAG_QUEST_USE_MULTIPLE
- 4096 = ITEM_FLAG_QUEST_GIVE
- 8192 = ITEM_FLAG_LOG
- 16384 = ITEM_FLAG_APPLICABLE

## Q4. antiflag (Spalte antiflag, bei Kombination die Werte addieren)
- 1 = ITEM_ANTIFLAG_FEMALE (Nicht für weiblich)
- 2 = ITEM_ANTIFLAG_MALE (Nicht für männlich)
- 4 = ITEM_ANTIFLAG_WARRIOR (Nicht für Krieger)
- 8 = ITEM_ANTIFLAG_ASSASSIN (Nicht für Ninja)
- 16 = ITEM_ANTIFLAG_SURA (Nicht für Sura)
- 32 = ITEM_ANTIFLAG_SHAMAN (Nicht für Schamane)
- 64 = ITEM_ANTIFLAG_GET (Nicht aufhebbar)
- 128 = ITEM_ANTIFLAG_DROP (Nicht droppbar)
- 256 = ITEM_ANTIFLAG_SELL (Nicht verkaufbar)
- 512 = ITEM_ANTIFLAG_EMPIRE_A (Nicht Rotes Reich)
- 1024 = ITEM_ANTIFLAG_EMPIRE_B (Nicht Gelbes Reich)
- 2048 = ITEM_ANTIFLAG_EMPIRE_C (Nicht Blaues Reich)
- 4096 = ITEM_ANTIFLAG_SAVE
- 8192 = ITEM_ANTIFLAG_GIVE (Nicht handelbar)
- 16384 = ITEM_ANTIFLAG_PKDROP (Kein Drop bei negativem Rang)
- 32768 = ITEM_ANTIFLAG_STACK (Nicht stapelbar)
- 65536 = ITEM_ANTIFLAG_MYSHOP (Nicht im eigenen Laden)
- 131072 = ITEM_ANTIFLAG_SAFEBOX (Nicht lagerbar)
- 262144 = ITEM_ANTIFLAG_WOLFMAN (Nicht für Lykaner)

## Q5. wearflag (Spalte wearflag)
- 1 = WEARABLE_BODY (Rüstung)
- 2 = WEARABLE_HEAD (Helm)
- 4 = WEARABLE_FOOTS (Schuhe)
- 8 = WEARABLE_WRIST (Armband)
- 16 = WEARABLE_WEAPON (Waffe)
- 32 = WEARABLE_NECK (Halskette)
- 64 = WEARABLE_EAR (Ohrringe)
- 128 = WEARABLE_UNIQUE (Spezial-Slot oben)
- 256 = WEARABLE_ARROW (Pfeil)
- 512 = WEARABLE_SHIELD (Schild)
- 1024 = WEARABLE_RING (Ring)
- 2048 = WEARABLE_BELT (Gürtel)
- 4096 = WEARABLE_PENDANT (Talisman)
- 8192 = WEARABLE_COSTUME_BODY (Kostüm-Rüstung)
- 16384 = WEARABLE_COSTUME_HAIR (Kostüm-Frisur)
- 32768 = WEARABLE_COSTUME_ACCE (Schulterband)
- 65536 = WEARABLE_COSTUME_WEAPON (Waffenskin)
- 131072 = WEARABLE_COSTUME_MOUNT (Reittier)
- 262144 = WEARABLE_COSTUME_PET (Pet)

## Q6. limittype0 / limittype1
- 0 = LIMIT_NONE
- 1 = LIMIT_LEVEL (Mindestlevel)
- 2 = LIMIT_STR
- 3 = LIMIT_DEX
- 4 = LIMIT_INT
- 5 = LIMIT_CON
- 7 = LIMIT_REAL_TIME (Laufzeit in Sekunden, auch offline)
- 8 = LIMIT_REAL_TIME_START_FIRST_USE (Laufzeit ab erster Benutzung)
- 9 = LIMIT_TIMER_BASED_ON_WEAR (Laufzeit nur beim Tragen)
