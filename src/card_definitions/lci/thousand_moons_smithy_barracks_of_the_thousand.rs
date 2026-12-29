const GNOME_SOLDIER: Card = Card::from_catalogue_id(5573);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(GNOME_SOLDIER, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_FIRST_MAIN,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::TapPermanents(5),
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ARTIFACT_OR_CREATURE,
                    amount: AmountValue::Fixed(5),
                    optional_skip: Some(1),
                },
                Instruction::TransformSource,
            ],
        },
    ],
    ..CardRules::EMPTY
};
