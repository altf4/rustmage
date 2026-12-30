// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE.union(Keywords::DECAYED),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]))
            },
            TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
            &[
                Instruction::ActivationX,
                Instruction::TargetsExactlyX,
                Instruction::put_counters(Subject::Targets, CounterKind::Decayed, 1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
