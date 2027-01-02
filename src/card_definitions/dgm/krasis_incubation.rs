pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::ATTACHED_CANT_ATTACK_OR_BLOCK,
            StaticAbilityFragment::AttachedActivationsProhibited,
        ],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::return_source(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Green, ChoiceColor::Blue],
        )),
        &[Instruction::put_counters(
            Subject::Attached,
            CounterKind::PlusOne,
            2,
        )],
    )],
    ..CardRules::EMPTY
};
