const HUMANS: &[BattlefieldFilter] = &[BattlefieldFilter {
    subtype: Some("Human"),
    ..BattlefieldFilter::YOURS
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            HUMANS,
            BattlefieldGroupEffect::Grant(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE)),
        )],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
