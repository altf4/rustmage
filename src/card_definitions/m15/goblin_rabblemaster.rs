pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OtherControlledSubtypeAttacksEachCombat("Goblin")],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            &[Instruction::create_tokens(
                Card::from_catalogue_id(19314),
                1,
            )],
        ),
        TriggeredAbility::attacks(&[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::OtherAttackingSubtypeCount("Goblin")),
            power: 1,
            toughness: 0,
        }]),
    ],
    ..CardRules::EMPTY
};
