// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                ..ActivationCost::mana_and_tap(ManaCost::RED)
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
                .with_self_sacrifice(),
            one(TargetRule::CREATURE),
            &[Instruction::damage(4)],
        ),
    ],
    ..CardRules::EMPTY
};
