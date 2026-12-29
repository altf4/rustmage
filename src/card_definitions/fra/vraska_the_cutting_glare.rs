// Authored from pinned Oracle and complete XMage source; awaiting rules tests.
const SIX_LANDS: StepGuard = StepGuard::Expression {
    value: StatValue::CONTROLLER_LANDS,
    minimum: Some(6),
    maximum: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: SIX_LANDS,
        },
        targets: one(TargetRule::opposing_permanent(0)),
        program: &[Instruction::DestroyAndCreateForController {
            token: Card(5302),
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};
