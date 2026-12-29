pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::BLACK).with_self_sacrifice(),
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::return_targets(
                ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
            )],
        )
    }],
    ..CardRules::EMPTY
};
