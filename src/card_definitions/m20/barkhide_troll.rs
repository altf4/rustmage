pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    enters: Counters {
        plus_one: 1,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::PlusOne), 1)),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::HEXPROOF,
        }],
    )],
    ..CardRules::EMPTY
};
