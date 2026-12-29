pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Blue, ChoiceColor::Green, ChoiceColor::Green],
                ))
                .with_self_sacrifice(),
                one(TargetRule::YOUR_CREATURE),
                &[Instruction::CreateCounteredCopyToken {
                    subject: Subject::Targets,
                    exceptions: CopyExceptions::NONE,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                }],
            )
        },
    ],
    ..CardRules::EMPTY
};
