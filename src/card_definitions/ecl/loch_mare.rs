// Direct typed behavior; complete Oracle body and pinned XMage sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    enters: Counters {
        minus_one: 3,
        plus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((None, 1)),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                remove: Some((None, 2)),
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue]))
            },
            one(TargetRule::CREATURE),
            &[
                Instruction::Tap(Subject::Targets),
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
