pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::TapAnyUntappedPermanents,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        subtype: Some("Gate"),
                        ..SacrificeFilter::LAND
                    },
                    amount: AmountValue::Fixed(0),
                    optional_skip: None,
                },
                Instruction::Draw(PlayerSet::Controller, AmountValue::RememberedCount),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::PermanentEntersYou {
                kinds: 2,
                nontoken: false,
                subtype: Some("Gate"),
                include_source: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
