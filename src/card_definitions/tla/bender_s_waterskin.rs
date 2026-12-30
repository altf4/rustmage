// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::UntapDuringOtherUntapSteps],
    }],
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    ..CardRules::EMPTY
};
