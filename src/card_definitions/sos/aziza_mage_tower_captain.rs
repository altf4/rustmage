// Complete typed Oracle behavior; see paired source provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::TapPermanents(3),
                players: PlayerSet::Controller,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(3),
                optional_skip: Some(1),
            },
            Instruction::COPY_SPELL,
        ],
    }],
    ..CardRules::EMPTY
};
