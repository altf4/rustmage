pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 17),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellsTargetingSourceGenericCost(2)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)),
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Island"),
                ..CountFilter::controlled(0)
            })),
            power: 1,
            toughness: -1,
        }],
    )],
    ..CardRules::EMPTY
};
