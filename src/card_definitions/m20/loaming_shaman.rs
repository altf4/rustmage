pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::up_to(
                usize::MAX,
                TargetRule::Grouped {
                    base: &TargetRule::graveyard(0, TargetRelation::Any),
                    constraint: TargetGroupConstraint::GraveyardOwnerOfPlayerGroup(0),
                },
            ),
        ]),
        program: &[Instruction::ShuffleGraveyardTargets {
            library: ShuffleLibrary::Target(0),
            cards_group: 1,
        }],
    }],
    ..CardRules::EMPTY
};
