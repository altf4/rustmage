pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                remove: Some((None, 1)),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
        )
    }],
    enters: Counters {
        plus_one: 0,
        minus_one: 2,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    ..CardRules::EMPTY
};
