// Authored from pinned Oracle and XMage sources.
const ARTIFACTS: CountFilter = CountFilter::controlled(ARTIFACT_KIND);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue]))
        },
        &[
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(ARTIFACTS)),
            ),
            Instruction::PutSourceInLibrary {
                origin: crate::engine::Zone::Battlefield,
                position: LibraryPosition::FromTop(3),
            },
        ],
    )],
    ..CardRules::EMPTY
};
