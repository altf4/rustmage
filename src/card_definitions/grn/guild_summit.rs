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
            condition: TriggerCondition::other_enters_you(EntryPredicate::Permanent {
                kinds: LAND_KIND,
                subtypes: &["Gate"],
                tokens: None,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
