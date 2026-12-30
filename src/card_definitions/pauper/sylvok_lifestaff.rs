pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::EQUIPPED_CREATURE_DIES,
        &[Instruction::gain_life(3)],
    )],
    activated: &[ActivatedAbility::equip(generic(1))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 0)],
    }],

    ..CardRules::EMPTY
};
