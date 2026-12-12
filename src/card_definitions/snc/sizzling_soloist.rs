// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherCreatureEntersYou,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::PreventTargetsBlockingThisTurn,
            Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
            Instruction::RequireTargetsAttackNextControllerCombat,
        ],
    }],
    ..CardRules::EMPTY
};
