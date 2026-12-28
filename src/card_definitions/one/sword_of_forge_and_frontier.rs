const BONUS: Stats = Stats {
    power: 2,
    toughness: 2,
};
const PROTECTION: Keywords = Keywords::PROTECTION_RED.union(Keywords::PROTECTION_GREEN);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(BONUS),
            StaticAbilityFragment::AttachmentKeywords(PROTECTION),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedDealtCombatDamageToPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::exile_and_play_this_turn(2),
            Instruction::AdditionalLandPlays(AmountValue::Fixed(1)),
        ],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::AttachSource],
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
