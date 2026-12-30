const fn controlled_subtype(subtype: &'static str) -> CountFilter {
    CountFilter {
        zone: CountZone::Battlefield,
        relation: CastRelation::You,
        kind: 0,
        exclude: 0,
        subtype: Some(subtype),
        basic: false,
        other: false,
        cards_only: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::ControlledForeignOwnedCreatureSubtype("Mercenary")],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::ExileTopLibrary {
            players: PlayerSet::Targeted,
            amount: AmountValue::Stat(StatValue::CountUnion(&[
                controlled_subtype("Assassin"),
                controlled_subtype("Mercenary"),
                controlled_subtype("Pirate"),
                controlled_subtype("Rogue"),
                controlled_subtype("Warlock"),
            ])),
            result: LibraryExile::Grant(ExileGrant {
                payment: ExilePayment::AnyType,
                ..ExileGrant::cast(ExileWindow::ThisTurn)
            }),
        }],
    }],
    ..CardRules::EMPTY
};
