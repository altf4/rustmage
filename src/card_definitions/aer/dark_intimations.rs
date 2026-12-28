// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    kinds: 1 | 64,
                    artifact_enchantment_or_token: false,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::Discard(PlayerSet::Opponent, 1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGraveyardToHand { kinds: 1 | 64 },
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    artifact_enchantment_or_token: false,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::PlaneswalkerSubtype("Bolas"),
                ordinal: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileSourceFromZone(TargetZone::Graveyard),
            Instruction::AddCastEntryCounters {
                kind: CounterKind::Loyalty,
                amount: AmountValue::Fixed(1),
            },
        ],
    }],
    ..CardRules::EMPTY
};
