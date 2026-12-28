const SOLDIERS: CreatureFilter = CreatureFilter {
    subtype: Some("Soldier"),
    ..CreatureFilter::ANY
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModifyCreatures {
            creatures: CreatureSet::Matching(&[SOLDIERS]),
            power: 1,
            toughness: 1,
            keywords: Keywords::FIRST_STRIKE,
        }],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: true,
        cost: ActivationCost {
            generic: 2,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
