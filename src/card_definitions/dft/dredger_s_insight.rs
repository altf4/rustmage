// Only artifact/creature departures trigger life; recovery is limited to this mill batch.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CardsLeaveGraveyard(17),
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::mill(PlayerSet::Controller, 4),
                Instruction::may_recover_milled(MilledFilter::Kinds(
                    CREATURE_KIND | LAND_KIND | ARTIFACT_KIND,
                )),
            ],
        },
    ],
    ..CardRules::EMPTY
};
