pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Source, 1, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfTurnedFaceUp,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::DiscardHand(PlayerSet::Controller),
                Instruction::draw(3),
            ],
        },
    ],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost {
                colored: [0, 0, 0, 1, 0, 0],
                generic: 5,
            },
            alternatives: &[],
            modifier: DisguiseCostModifier::GenericReduction(StatValue::Count(
                CountFilter::in_your_graveyard(INSTANT_OR_SORCERY),
            )),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
