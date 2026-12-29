// Direct typed rules from the pinned Oracle and XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        cost: ActivationCost::TAP,
        program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
            colors: colors::ALL,
            amount: &StatValue::ControllerLife,
        })],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
