const WHITE: [u32; 6] = [1, 0, 0, 0, 0, 0];
const TAP: ActivatedAbility =
    ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Fixed(WHITE))]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost {
                generic: 1,
                colored: WHITE,
            })
            .with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
