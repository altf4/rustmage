pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[CastFilter::Noncreature, CastFilter::Subtype("Dragon")]),
            ordinal: None,
        },
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::grow(Subject::Source, 2, 0)],
    }],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Runescale Stormbrood // Chilling Screech"),
        omen_spell: Some(Card(5231)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
