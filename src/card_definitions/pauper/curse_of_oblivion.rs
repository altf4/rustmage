pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Player {
        opponent_only: false,
    })),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::EnchantedPlayerTurn,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::Any,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileGraveyard,
            players: PlayerSet::Active,
            filter: SacrificeFilter {
                kinds: 0,
                keywords: Keywords::NONE,
                other: false,
                source_only: false,
                nonland: false,
                tokens: None,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
            amount: 2,
            optional_skip: None,
        }],
    }],
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
