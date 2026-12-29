const ACTIVATE: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::PROTECTION_PLANESWALKERS,
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD),
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::mana(generic(1)),
            targets: one(TargetRule::PLANESWALKER),
            program: &[Instruction::damage(1)],
            ..ACTIVATE
        },
        ActivatedAbility {
            cost: ActivationCost::mana(generic(3)),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
            ..ACTIVATE
        },
    ],
    ..CardRules::EMPTY
};
