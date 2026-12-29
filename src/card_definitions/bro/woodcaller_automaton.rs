pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: one(TargetRule::your_permanent(LAND_KIND)),
        program: &[
            Instruction::Untap(Subject::Targets),
            Instruction::AnimateTargetsWithSourceStats(AnimationSpec {
                creature_types: AnimationCreatureTypes::Additional(&["Treefolk"]),
                keywords: Keywords::HASTE,
                ..AnimationSpec::PERMANENT
            }),
        ],
    }],
    extras: &CardExtras {
        prototype: Some(Card(6967)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
