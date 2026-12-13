pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::ChangeTargetCreatureForm(AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Named(&["Dragon"]),
            base: Some((4, 4)),
            keywords: Keywords::FLYING,
            duration: AnimationDuration::EndOfTurn,
        })],
    ),

    ..CardRules::EMPTY
};
