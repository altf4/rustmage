pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::in_your_graveyard(INSTANT_OR_SORCERY)),
        &[
            Instruction::PutOwnGraveyardTargetsOnTop,
            Instruction::ensure_army(Card::from_catalogue_id(15270)),
            Instruction::amass(&["Orc"], 2),
        ],
    ),
    ..CardRules::EMPTY
};
