pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: PERMANENT_KINDS,
            nonland: true,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[
            Instruction::may(4),
            Instruction::IfEventObjectSubtype {
                subtype: "Plains",
                skip: 2,
            },
            Instruction::ReturnGraveyardTargetsToHandOrBattlefield {
                maximum_mana_value: u64::MAX,
                bargain_only: false,
            },
            Instruction::Skip(1),
            Instruction::RETURN_TO_HAND,
        ],
    }],
    ..CardRules::EMPTY
};
