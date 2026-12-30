pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Any),
        &[Instruction::damage_amount(AmountValue::SourcePower)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS,
                Keywords::HASTE,
            )),
            StaticAbilityFragment::ControlledCreatureActivation(0),
        ],
    }],
    ..CardRules::EMPTY
};
