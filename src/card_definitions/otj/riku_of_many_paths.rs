// Complete typed behavior from the pinned Oracle and XMage implementation.
const EXILE: Instruction = Instruction::exile_and_play_through_next_turn(1);
const COUNTER: Instruction = Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1);
const TRAMPLE: Instruction = Instruction::GrantKeywords {
    subject: Subject::Source,
    keywords: Keywords::TRAMPLE,
};
const BIRD: Instruction = Instruction::create_tokens(Card(5616), 1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ModalSpellCastByYou,
        &[Instruction::Modal {
            modes: &[
                SpellMode::no_modes("Choose no modes"),
                SpellMode::untargeted("Exile and play the top card", &[EXILE]),
                SpellMode::untargeted("Counter and trample", &[COUNTER, TRAMPLE]),
                SpellMode::untargeted(
                    "Exile and play the top card, and counter and trample",
                    &[EXILE, COUNTER, TRAMPLE],
                ),
                SpellMode::untargeted("Create a Bird", &[BIRD]),
                SpellMode::untargeted(
                    "Exile and play the top card, and create a Bird",
                    &[EXILE, BIRD],
                ),
                SpellMode::untargeted(
                    "Counter and trample, and create a Bird",
                    &[COUNTER, TRAMPLE, BIRD],
                ),
                SpellMode::untargeted(
                    "Exile and play the top card, counter and trample, and create a Bird",
                    &[EXILE, COUNTER, TRAMPLE, BIRD],
                ),
            ],
            selection: ModeSelection::UpToX(&[0, 1, 1, 2, 1, 2, 2, 3]),
        }],
    )],
    ..CardRules::EMPTY
};
