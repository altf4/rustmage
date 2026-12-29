// Direct Oracle behavior; the reflexive trigger targets after a complete mill.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::MillThenReflexive {
                amount: 4,
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::in_your_graveyard(LAND_KIND)),
            program: &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
        },
    ],
    ..CardRules::EMPTY
};
