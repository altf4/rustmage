pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::GREEN),
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::WHITE),
            one(TargetRule::Any),
            &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(1),
            }],
        ),
    ],
    ..CardRules::EMPTY
};
