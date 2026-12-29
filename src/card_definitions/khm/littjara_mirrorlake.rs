const TAP: ActivatedAbility = ActivatedAbility::TAP_BLUE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Blue, ChoiceColor::Green, ChoiceColor::Green],
                ))
            },
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::CreateCounteredCopyToken {
                subject: Subject::Targets,
                exceptions: CopyExceptions::NONE,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
            sorcery: true,
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
