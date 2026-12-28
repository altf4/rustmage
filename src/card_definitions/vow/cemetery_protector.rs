pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLASH,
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
            condition: TriggerCondition::SpellCastOrLandPlayedSharingLinkedType(CastRelation::You),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5254), 1)],
        },
    ],
    ..CardRules::EMPTY
};
