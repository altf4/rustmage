const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    activated: &[
        COLORLESS,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..COLORLESS.cost
            },
            program: &[Instruction::AddMana(ManaProduction::Choice {
                mask: (1 << 1) | (1 << 2) | (1 << 3),
                amount: 1,
            })],
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
