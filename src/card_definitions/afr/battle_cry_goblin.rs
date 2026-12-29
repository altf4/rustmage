pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksWithTotalPowerAtLeast(6),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(5324),
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 1, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_PERMANENTS,
            predicates: &[TargetPredicate::Subtype("Goblin")],
            effect: BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::HASTE,
            },
        }],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],

    ..CardRules::EMPTY
};
