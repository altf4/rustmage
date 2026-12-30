// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            subtypes: &["Saproling"],
            ..DepartureRule::YOUR_PERMANENT_DIES
        },
        &[
            Instruction::DamagePlayers(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(4)),
        &[Instruction::create_tokens(Card::from_catalogue_id(6979), 1)],
    )],
    ..CardRules::EMPTY
};
