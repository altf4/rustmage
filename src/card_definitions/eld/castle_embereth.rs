const RED: ActivatedAbility = ActivatedAbility::TAP_RED;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtype("Mountain"),
    activated: &[
        RED,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                colored: [0, 0, 0, 2, 0, 0],
                mana_component: true,
                ..RED.cost
            },
            program: &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                1,
                0,
            )],
            ..RED
        },
    ],
    ..CardRules::EMPTY
};
