pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[
                CreatureFilter::OTHER_YOURS.with_subtype("Wolf"),
                CreatureFilter::OTHER_YOURS.with_subtype("Werewolf"),
            ],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(StatValue::SpellsCastThisTurn, 0),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5412), 1)],
    )],
    ..CardRules::EMPTY
};
