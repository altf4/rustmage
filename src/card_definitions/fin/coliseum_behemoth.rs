pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Destroy target artifact or enchantment.",
                targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
                program: &[Instruction::DESTROY],
            },
            SpellMode {
                text: "Draw a card.",
                targets: TargetPlan::NONE,
                program: &[Instruction::draw(1)],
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
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
