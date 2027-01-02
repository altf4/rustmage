const MARKED: TargetPlan = one(TargetRule::Filtered {
    base: &TargetRule::CREATURE,
    predicate: &TargetPredicate::HasCounter(CounterKind::Fate),
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(1)),
            one(TargetRule::OTHER_CREATURE),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::Fate,
                1,
            )],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::WHITE),
            MARKED,
            &[Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            }],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::BLACK),
            MARKED,
            &[
                Instruction::EXILE,
                Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(2)),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
