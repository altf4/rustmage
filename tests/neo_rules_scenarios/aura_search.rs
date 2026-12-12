use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeEntersIfCastByController("Aura"),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::SearchUniquelyNamedAuraForSourceAtMostEventManaValue,
        ],
    }],
    ..CardRules::EMPTY
};
fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
#[test]
fn aura_search_uses_actual_caster_live_controlled_names_and_the_exact_attachment_recipient() {
    let p = Player::P0;
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &OBSERVER)]);
    let mut g = scenario(p);
    let source = spawn(&mut g, p, bear, Zone::Battlefield);
    let host = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let origin = put(&mut g, p, "Pacifism", Zone::Hand);
    let same = put(&mut g, p, "Pacifism", Zone::Library);
    let cheap = put(&mut g, p, "Ethereal Armor", Zone::Library);
    let expensive = put(&mut g, p, "Charmed Sleep", Zone::Library);
    let wrong = put(&mut g, p, "Grizzly Bears", Zone::Library);
    cast(&mut g, origin, Some(Target::Card(host)));
    let mut other_caster = g.clone();
    other_caster
        .state
        .stack
        .last_mut()
        .unwrap()
        .cast
        .as_mut()
        .unwrap()
        .caster = p.other();
    pass_pair(&mut other_caster);
    assert!(other_caster.on_battlefield(origin));
    assert!(other_caster.state.stack.is_empty());
    pass_pair(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    let mut leaves = g.clone();
    let mut lost_source = g.clone();
    let mut decline = g.clone();
    pass_pair(&mut decline);
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(cheap).zone, Zone::Library);
    leaves.move_object(origin, Zone::Graveyard);
    lost_source.move_object(source, Zone::Exile);
    lost_source.move_object(source, Zone::Battlefield);
    for branch in [&mut g, &mut leaves, &mut lost_source] {
        pass_pair(branch);
        act(branch, Action::ChooseOptional { accept: true });
        assert!(branch.observe(p).search_choice.is_some());
        assert!(branch.observe(p.other()).search_choice.is_none());
        reject(branch, Action::ChooseSearch { card: expensive });
        reject(branch, Action::ChooseSearch { card: wrong });
    }
    reject(&mut g, Action::ChooseSearch { card: same });
    act(&mut leaves, Action::ChooseSearch { card: same });
    act(&mut leaves, Action::FinishSearch);
    assert_eq!(
        leaves.object_view(same).attached_to,
        Some(leaves.object_ref(source))
    );
    act(&mut lost_source, Action::ChooseSearch { card: cheap });
    act(&mut lost_source, Action::FinishSearch);
    assert_eq!(lost_source.object_view(cheap).zone, Zone::Library);
    act(&mut g, Action::ChooseSearch { card: cheap });
    let saved = g.snapshot();
    let mut indexed = g.clone();
    let i = g
        .legal_actions()
        .iter()
        .position(|a| *a == Action::FinishSearch)
        .unwrap();
    indexed.apply_index(p, g.revision(), i).unwrap();
    act(&mut g, Action::FinishSearch);
    assert_eq!(indexed.snapshot(), g.snapshot());
    assert_eq!(g.object_view(cheap).attached_to, Some(g.object_ref(source)));
    assert!(g.state.stack.is_empty());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.object_view(cheap).zone, Zone::Library);
}
