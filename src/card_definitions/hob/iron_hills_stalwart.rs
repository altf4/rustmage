// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(ARTIFACT_KIND),
                predicate: &TargetPredicate::Subtype("Equipment"),
            }),
            TargetSpec::up_to(1, TargetRule::YOUR_CREATURE),
        ]),
        program: &[Instruction::AttachEquipmentByGroups {
            equipment: 0,
            recipient: 1,
        }],
    }],
    ..CardRules::EMPTY
};
