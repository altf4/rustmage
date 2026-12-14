pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 2,
            colored: [1, 0, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileControlledUntilSourceLeaves {
                excluded_subtype: Some("Angel"),
            },
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                kinds: 1,
                source_only: false,
                other: false,
                nonland: false,
                tokens: None,
                keywords: Keywords::NONE,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
            amount: 0,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
