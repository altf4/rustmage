// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
            },
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtMost(3),
            }),
            &[
                Instruction::GainControlUntilEndTurn,
                Instruction::Untap(Subject::Targets),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::HASTE,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
