pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::ExileGraveyardArrival {
            from: TriggerObject::Source,
            result: ArrivalExile::Only,
        },
    ])],
    ..CardRules::EMPTY
};
