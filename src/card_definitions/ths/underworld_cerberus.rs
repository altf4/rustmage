pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::MIN_THREE_BLOCKERS,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeTargeted],
    }],
    triggers: &[TriggeredAbility::dies(&[
        Instruction::ExileGraveyardArrival {
            from: TriggerObject::Source,
            result: ArrivalExile::Only,
        },
        Instruction::ReturnEachGraveyardKindsToHand(CREATURE_KIND),
    ])],
    ..CardRules::EMPTY
};
