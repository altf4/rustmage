const HUMAN: Card = Card::from_catalogue_id(5254);
const WHITE: ActivatedAbility = ActivatedAbility::TAP_WHITE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessControlsSubtype("Plains"),
    activated: &[
        WHITE,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [2, 0, 0, 0, 0, 0],
                mana_component: true,
                ..WHITE.cost
            },
            program: &[Instruction::create_tokens(HUMAN, 1)],
            ..WHITE
        },
    ],
    ..CardRules::EMPTY
};
