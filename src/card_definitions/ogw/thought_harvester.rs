pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Colorless,
            ordinal: None,
        },
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::ExileTopLibrary {
            players: PlayerSet::Targeted,
            amount: AmountValue::Fixed(1),
            result: LibraryExile::Only,
        }],
    }],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
