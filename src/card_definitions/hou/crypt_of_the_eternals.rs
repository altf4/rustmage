const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(1)])],
    activated: &[
        COLORLESS,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..COLORLESS.cost
            },
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: colors::BLUE | colors::BLACK | colors::RED,
                amount: 1,
            })],
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
