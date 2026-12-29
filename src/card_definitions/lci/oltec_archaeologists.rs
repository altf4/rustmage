// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Return target artifact card from your graveyard to your hand.",
                targets: one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
                program: &[Instruction::RETURN_TO_HAND],
            },
            SpellMode {
                text: "Scry 3.",
                targets: TargetPlan::NONE,
                program: &[Instruction::scry(3)],
            },
        ])],
    }],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    ..CardRules::EMPTY
};
