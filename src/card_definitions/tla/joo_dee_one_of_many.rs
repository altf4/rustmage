// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
            },
            &[
                Instruction::surveil(1),
                Instruction::CreateCopyTokenWithExceptions {
                    subject: Subject::Source,
                    amount: 1,
                    exceptions: CopyExceptions::NONE,
                },
                Instruction::sacrifice(
                    PlayerSet::Controller,
                    SacrificeFilter::ARTIFACT_OR_CREATURE,
                    1,
                ),
            ],
        )
    }],
    ..CardRules::EMPTY
};
