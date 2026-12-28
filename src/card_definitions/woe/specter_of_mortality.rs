// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileGraveyardCreaturesReflexive { ability: 1 },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(0),
                optional_skip: None,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowCreaturesScaled {
                filter: CreatureFilter {
                    other: true,
                    ..CreatureFilter::ANY
                },
                excluding_subtype: None,
                amount: AmountValue::ReflexiveSubjectCount,
                power: -1,
                toughness: -1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
