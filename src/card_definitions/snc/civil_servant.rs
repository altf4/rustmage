const TAP_CITIZEN: ResolutionCost = ResolutionCost {
    objects: Some(ResolutionObjectCost {
        cost: AdditionalCost {
            kind: EffectChoiceKind::TapPermanents(1),
            filter: SacrificeFilter {
                other: true,
                subtype: Some("Citizen"),
                ..SacrificeFilter::ANY
            },
        },
        count: 1,
    }),
    ..ResolutionCost::FREE
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCostsFor {
                players: PlayerSet::Controller,
                costs: &[TAP_CITIZEN],
                skip: 2,
            },
            Instruction::Grow {
                subject: Subject::Source,
                power: 1,
                toughness: 0,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::LIFELINK,
            },
        ],
    }],
    ..CardRules::EMPTY
};
