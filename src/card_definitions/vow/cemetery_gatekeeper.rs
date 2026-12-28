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
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
                Instruction::LinkRememberedExiledCards,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCastOrLandPlayedSharingLinkedType(CastRelation::Any),
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::EventPlayer, 2)],
        },
    ],
    ..CardRules::EMPTY
};
