const GNOME_SOLDIER: Card = Card::from_catalogue_id(5573);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::TAP_WHITE],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCastUsingSourceMana(CastFilter::AnyOf(&[
            CastFilter::Artifact,
            CastFilter::Creature,
        ])),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(GNOME_SOLDIER, 1)],
    }],
    ..CardRules::EMPTY
};
