use crate::interoperability::{apply_observed, cast_fixture, continue_decision, finish_resolution};
use rustmage_core::{cards::*, engine::*};

#[test]
fn modal_spells_publish_each_committed_choice_and_produce_distinct_outcomes() {
    let owner = Player::P1;
    for (id, count) in [(8595, 2), (8631, 3), (8632, 3), (8633, 2), (8634, 2)] {
        let physical = Card::from_catalogue_id(id);
        let (mut game, card) = cast_fixture(owner, physical);
        let (mut budget, generic) = physical.cost();
        budget[5] += generic;
        game.state.players[owner.index()].mana = budget;
        let before = game.observe(owner);
        let start = before
            .actions
            .iter()
            .position(|a| *a == Action::AnnounceCast { card })
            .unwrap();
        apply_observed(&mut game, &before, start);
        let choice = game.observe(owner);
        let modes: Vec<_> = choice
            .actions
            .iter()
            .enumerate()
            .filter_map(|(index, action)| {
                if let Action::ChooseMode { mode } = action {
                    Some((index, *mode))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(modes.len(), count, "{physical:?}");
        assert!(game.observe(owner.other()).actions.is_empty());
        let root = game.snapshot();
        let mut outcomes = Vec::new();
        for (index, mode) in modes {
            let mut branch = game.clone();
            apply_observed(&mut branch, &choice, index);
            for _ in 0..24 {
                let view = branch.observe(branch.actor().unwrap());
                if !view.stack.is_empty() {
                    break;
                }
                continue_decision(&mut branch, &view);
            }
            for viewer in [owner, owner.other()] {
                let public = branch.observe(viewer);
                let spell = public.stack.last().unwrap();
                assert_eq!(spell.kind, StackKind::Spell);
                assert_eq!(spell.source_identity().unwrap().1, physical);
                assert_eq!(spell.mode, Some(mode), "{physical:?}");
                for target in &spell.targets {
                    if let Some(object) = target.object {
                        assert!(public.objects.iter().any(|o| o.reference == object));
                    }
                }
            }
            finish_resolution(&mut branch);
            let after = branch.observe(owner);
            assert!(
                after
                    .objects
                    .iter()
                    .any(|o| o.id == card && o.zone == Zone::Graveyard)
            );
            // Compare visible game objects, excluding the finished spell. Its
            // public mode record alone cannot prove that different effects ran.
            let objects: Vec<_> = after.objects.into_iter().filter(|o| o.id != card).collect();
            assert!(
                !outcomes.contains(&objects),
                "{physical:?} mode {mode} repeated a previous outcome"
            );
            outcomes.push(objects);
            assert_eq!(game.snapshot(), root);
        }
    }
}
