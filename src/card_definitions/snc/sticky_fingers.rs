// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::AttachedToSource,
                ..DepartureRule::CREATURE_DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::MENACE),
            StaticAbilityFragment::AttachmentTrigger(0),
        ],
    }],
    ..CardRules::EMPTY
};
