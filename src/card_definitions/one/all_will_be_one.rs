const OPPOSING_DAMAGE_TARGET: TargetRule = TargetRule::Union(&[
    TargetRule::Player {
        opponent_only: true,
    },
    TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1 | 64,
        relation: 1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    },
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CountersPlacedOnRecipientByYou,
        targets: one(OPPOSING_DAMAGE_TARGET),
        program: &[Instruction::DamageScaled(
            AmountValue::CounterPlacementAmount,
        )],
    }],
    ..CardRules::EMPTY
};
