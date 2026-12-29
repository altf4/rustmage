const LOOT: ActivatedAbility =
    ActivatedAbility::tap(&[Instruction::draw(1), Instruction::discard(1)]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[
        LOOT,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                2,
                &[ChoiceColor::Blue, ChoiceColor::Black],
            ))
            .with_self_sacrifice(),
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::return_targets(ReturnSpec::OWNER)],
        ),
    ],
    ..CardRules::EMPTY
};
