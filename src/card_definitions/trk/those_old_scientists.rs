// Oracle reviewed; the pinned XMage class is absent. Chapter III moves all
// chosen cards together, then each affected owner shuffles once.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(2), Instruction::discard(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::up_to(
                1,
                TargetRule::in_your_graveyard(ARTIFACT_KIND | INSTANT_OR_SORCERY),
            ),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::up_to(2, TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::ShuffleGraveyardTargets {
                library: ShuffleLibrary::Owners,
                cards_group: 0,
            }],
        },
    ],
    ..CardRules::EMPTY
};
