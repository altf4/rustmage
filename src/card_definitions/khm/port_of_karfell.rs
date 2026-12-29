const TAP: ActivatedAbility = ActivatedAbility::TAP_BLUE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 1, 2, 0, 0, 0],
                generic: 3,
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(4)),
                Instruction::ChooseGraveyardCreatureReturnTapped,
            ],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
