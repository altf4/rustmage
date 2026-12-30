//! Reconstruct both stages of a mandatory untap selection from played history.
use super::*;

const LIMIT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentUntapStepLimit(2)],
    }],
    ..CardRules::EMPTY
};
const EMBLEM_AND_TAP: CardRules = spell(&[
    Instruction::CreateEmblem(Card::from_catalogue_id(6080)),
    Instruction::affect_group(
        BattlefieldGroup::OPPOSING_CREATURES,
        BattlefieldGroupEffect::Tap,
    ),
]);
const CREATURE: CardRules = opener(2, 2);

pub(super) fn exercise(audit: &mut Audit) {
    let names = ["Bear Cub", "Grizzly Bears", "Hill Giant"];
    let mut trial = Deal::new(&["Opt"])
        .other(&names)
        .rules("Opt", &EMBLEM_AND_TAP)
        .rules("@emblem/mom-wrenn-realmbreaker", &LIMIT)
        .rules(names[0], &CREATURE)
        .rules(names[1], &CREATURE)
        .rules(names[2], &CREATURE)
        .start(audit);
    trial.resolve("Opt");
    let ids = names.map(|name| trial.id(name));
    assert!(ids.iter().all(|&id| trial.game().object_view(id).tapped));
    for _ in 0..30 {
        if trial.game().state.active == P1
            && matches!(trial.game().state.step, Step::Untap | Step::Upkeep)
        {
            break;
        }
        trial.pick(|action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_eq!(trial.game().state.step, Step::Untap);
    assert_eq!(trial.game().actor(), Some(P1));
    let [first, second, stays] = ids.map(|id| trial.game().object_ref(id));
    let choose = |object| Action::ChooseEffectObject { object };
    trial.reject(Action::Pass);
    trial.act(choose(first));
    assert!(ids.iter().all(|&id| trial.game().object_view(id).tapped));
    trial.reject(choose(first));
    trial.act(choose(second));
    assert_eq!(trial.game().state.step, Step::Upkeep);
    assert!(!trial.game().object_view(first.card).tapped);
    assert!(!trial.game().object_view(second.card).tapped);
    assert!(trial.game().object_view(stays.card).tapped);
}
