const VAMPIRE: Card = Card::from_catalogue_id(5575);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledNontokenCreatureTypeAttackDeclaration(CreatureType::printed(
            "Vampire",
        )),
        &[Instruction::create_tokens(VAMPIRE, 1)],
    )],
    ..CardRules::EMPTY
};
