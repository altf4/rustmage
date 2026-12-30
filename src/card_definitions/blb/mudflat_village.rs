const GRAVEYARD: TargetRule = TargetRule::in_your_graveyard(0);

const fn subtype(predicate: &'static TargetPredicate) -> TargetRule {
    TargetRule::Filtered {
        base: &GRAVEYARD,
        predicate,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colored(ChoiceColor::Black, 1),
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpells),
        })]),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
                .with_self_sacrifice(),
            one(TargetRule::Union(&[
                subtype(&TargetPredicate::Subtype("Bat")),
                subtype(&TargetPredicate::Subtype("Lizard")),
                subtype(&TargetPredicate::Subtype("Rat")),
                subtype(&TargetPredicate::Subtype("Squirrel")),
            ])),
            &[Instruction::RETURN_TO_HAND],
        ),
    ],
    ..CardRules::EMPTY
};
