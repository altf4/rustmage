const OWN_GRAVEYARD: TargetRule = TargetRule::in_your_graveyard(0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &OWN_GRAVEYARD,
                predicate: &TargetPredicate::Subtype("Elf"),
            },
            predicate: &TargetPredicate::OtherThanPhysicalSource,
        }),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
