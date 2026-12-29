const TAP: ActivatedAbility = ActivatedAbility::TAP_BLUE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 1, 0, 0, 2, 0],
                generic: 2,
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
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
