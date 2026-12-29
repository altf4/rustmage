pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::CREATURE_DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileEventGraveyardCardLinked],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(2, 0)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachedLinkedExileKeywords(
                Keywords::FLYING
                    .union(Keywords::FIRST_STRIKE)
                    .union(Keywords::DOUBLE_STRIKE)
                    .union(Keywords::DEATHTOUCH)
                    .union(Keywords::HASTE)
                    .union(Keywords::HEXPROOF_ABILITIES)
                    .union(Keywords::INDESTRUCTIBLE)
                    .union(Keywords::LIFELINK)
                    .union(Keywords::MENACE)
                    .union(Keywords::PROTECTION_ABILITIES)
                    .union(Keywords::REACH)
                    .union(Keywords::TRAMPLE)
                    .union(Keywords::VIGILANCE),
            )],
        },
    ],
    ..CardRules::EMPTY
};
