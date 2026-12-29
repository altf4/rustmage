// Oracle and official Star Trek release notes reviewed; XMage class absent at the pinned revision.
const NONTOKEN_ARTIFACT_OR_CREATURE: TargetRule = TargetRule::Filtered {
    base: &TargetRule::ARTIFACT_OR_CREATURE,
    predicate: &TargetPredicate::Nontoken,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::up_to(1, NONTOKEN_ARTIFACT_OR_CREATURE),
            program: &[Instruction::EXILE_LINKED],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5296), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ReturnLinkedExileToBattlefield,
                Instruction::gain_life(2),
            ],
        },
    ],
    ..CardRules::EMPTY
};
