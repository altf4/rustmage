pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::BLACK,
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::YOUR_OTHER_CREATURE_DIES.nontoken(),
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
