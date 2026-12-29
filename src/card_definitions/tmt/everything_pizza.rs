// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::reveal_to_hand(SearchFilter::BasicLand, 1),
    )])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(2, &ChoiceColor::ALL))
        },
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::one(TargetRule::Any),
            TargetSpec::up_to(1, TargetRule::CREATURE),
        ]),
        &[
            Instruction::SelectGroup(0),
            Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(3)),
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::SelectGroup(1),
            Instruction::damage(3),
            Instruction::SelectGroup(2),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
        ],
    )],
    ..CardRules::EMPTY
};
