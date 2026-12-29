// Directly authored from complete pinned Oracle and XMage executable behavior.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokensReflexive {
            token: Card(5286),
            amount: 2,
            ability: 0,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Tap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
