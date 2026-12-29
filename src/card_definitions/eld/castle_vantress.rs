const BLUE: ActivatedAbility = ActivatedAbility::TAP_BLUE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtype("Island"),
    activated: &[
        BLUE,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [0, 2, 0, 0, 0, 0],
                mana_component: true,
                ..BLUE.cost
            },
            program: &[Instruction::scry(2)],
            ..BLUE
        },
    ],
    ..CardRules::EMPTY
};
