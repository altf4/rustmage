pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: ARTIFACT_KIND,
            max_mana: 3,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[
            Instruction::ReturnGraveyardTargetsWithHasteAndDelayedSacrifice {
                permanent_haste: true,
            },
        ],
    }],
    ..CardRules::EMPTY
};
