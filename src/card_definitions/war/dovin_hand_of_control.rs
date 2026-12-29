pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::loyalty(
        -1,
        one(TargetRule::opposing_permanent(0)),
        &[Instruction::PreventDamageFromAndToTargetsUntilNextTurn],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellKindTax {
            kinds: ARTIFACT_KIND | INSTANT_OR_SORCERY,
            generic: 1,
        }],
    }],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
