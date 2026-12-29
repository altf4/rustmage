// Pinned Oracle and complete XMage class: landfall mana and paid land sacrifice.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::AddMana(ManaProduction::Choice {
            mask: colors::RED | colors::GREEN,
            amount: 1,
        })],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::LAND)),
            ..ActivationCost::mana(generic(3))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
