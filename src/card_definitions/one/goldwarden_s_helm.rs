pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::JobSelect {
        token: Card(6678),
    }])],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(
        1,
        &[ChoiceColor::White],
    ))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(0, 1)],
    }],
    ..CardRules::EMPTY
};
