pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::IfTargetManaValueAtMostAmount {
                maximum: AmountValue::Stat(StatValue::ControllerDomain),
                skip: 2,
            },
            Instruction::ReturnTargets(ReturnSpec::OWNER),
            Instruction::Skip(1),
            Instruction::ReturnToHand,
        ],
    }],
    ..CardRules::EMPTY
};
