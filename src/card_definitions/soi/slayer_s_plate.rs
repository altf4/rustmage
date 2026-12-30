pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(4, 2)],
    }],
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subtypes: &["Human"],
            ..DepartureRule::EQUIPPED_CREATURE_DIES
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5342), 1)],
    )],
    ..CardRules::EMPTY
};
