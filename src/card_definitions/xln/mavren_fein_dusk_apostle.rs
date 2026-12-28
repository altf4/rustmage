const VAMPIRE: Card = Card::from_catalogue_id(5575);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledNontokenCreatureTypeAttackDeclaration(
            CreatureType::printed("Vampire"),
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensScaled {
            token: VAMPIRE,
            amount: AmountValue::Fixed(1),
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
