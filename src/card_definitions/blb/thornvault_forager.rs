// Direct typed behavior from pinned Oracle and XMage sources.
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const TAP_ABILITY: ActivatedAbility =
    ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Fixed(GREEN))]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        TAP_ABILITY,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Forage,
                    filter: SacrificeFilter::ANY,
                }),
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::Combination {
                mask: colors::ALL,
                amount: 2,
            })],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost {
                generic: 3,
                colored: GREEN,
            }),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Squirrel"),
                1,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
