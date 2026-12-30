const ATTACKER: TargetRule = TargetRule::Filtered {
    base: &TargetRule::CREATURE,
    predicate: &TargetPredicate::Attacking,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &ATTACKER,
                predicate: &TargetPredicate::Subtype("Wolf"),
            },
            TargetRule::Filtered {
                base: &ATTACKER,
                predicate: &TargetPredicate::Subtype("Werewolf"),
            },
        ])),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    )],
    ..CardRules::EMPTY
};
