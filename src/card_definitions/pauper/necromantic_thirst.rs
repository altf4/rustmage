pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedDealtCombatDamageToPlayer,
        targets: one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            min_mana: 0,
            max_mana: u32::MAX,
            tapped: false,
        }),
        program: &[Instruction::May { skip: 1 }, Instruction::ReturnToHand],
    }],

    ..CardRules::EMPTY
};
