pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardOneReflexiveManaValueMatching {
                kinds: 4 | 8,
                ability: 0,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 64,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[Instruction::DamageScaled(
            AmountValue::DiscardedCardManaValue,
        )],
    }],
    ..CardRules::EMPTY
};
