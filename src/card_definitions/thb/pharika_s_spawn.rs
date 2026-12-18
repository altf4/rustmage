pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersEscaped,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeCreaturesExceptSubtype("Gorgon"),
            players: PlayerSet::Opponent,
            filter: SacrificeFilter {
                kinds: 1,
                keywords: Keywords::NONE,
                source_only: false,
                nonland: false,
                other: false,
                tokens: None,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
            amount: 1,
            optional_skip: None,
        }],
    }],
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 5,
                colored: [0, 0, 1, 0, 0, 0],
            },
            3,
        )),
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::IfEscaped {
                escaped: 2,
                otherwise: 0,
            },
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
