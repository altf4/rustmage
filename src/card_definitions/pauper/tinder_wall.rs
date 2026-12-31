pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::ZERO.with_self_sacrifice(),
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Red,
                2,
            ))],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::RED).with_self_sacrifice(),
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::BlockedBySource,
            }),
            &[Instruction::damage(2)],
        ),
    ],
    ..CardRules::EMPTY
};
