pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileCardFromAnyGraveyardRemember,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        kinds: 0,
                        keywords: Keywords::NONE,
                        nonland: false,
                        source_only: false,
                        other: false,
                        subtype: None,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                    },
                    amount: 1,
                    optional_skip: None,
                },
                Instruction::LinkRememberedExiledCards,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCastOrLandPlayedSharingLinkedType(CastRelation::Any),
            targets: TargetPlan::NONE,
            program: &[Instruction::DamagePlayers(PlayerSet::EventPlayer, 2)],
        },
    ],
    ..CardRules::EMPTY
};
