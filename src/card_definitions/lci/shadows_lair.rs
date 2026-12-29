const TAP: ActivatedAbility = ActivatedAbility::TAP_BLACK;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 1, 0, 0, 0],
                mana_component: true,
                remove: Some((Some(CounterKind::Dread), 1)),
                ..TAP.cost
            },
            program: &[Instruction::draw(1), Instruction::lose_life(1)],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
