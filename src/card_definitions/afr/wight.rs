pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DamagedCreatureDies,
        &[
            Instruction::create_tapped_tokens(Card::from_catalogue_id(5258), 1),
            Instruction::ExileGraveyardArrival {
                from: TriggerObject::Event,
                result: ArrivalExile::Only,
            },
        ],
    )],
    entry: EntryTapped::Always,

    ..CardRules::EMPTY
};
