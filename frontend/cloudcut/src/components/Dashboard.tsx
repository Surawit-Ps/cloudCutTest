import { useState, useEffect } from 'react';
import { useNavigate } from 'react-router-dom';
import {
  Film,
  Plus,
  Search,
  MoreVertical,
  Edit3,
  Trash2,
  Copy,
  Clock,
  Calendar,
} from 'lucide-react';
import * as api from '../api/client';
import { useEditorStore } from '../store/editorStore';
import type { Project } from '../types';

export function Dashboard() {
  const navigate = useNavigate();
  const [projects, setProjects] = useState<Project[]>([]);
  const [searchQuery, setSearchQuery] = useState('');
  const [isCreating, setIsCreating] = useState(false);
  const [newProjectName, setNewProjectName] = useState('');
  const { setCurrentProject } = useEditorStore();

  useEffect(() => {
    loadProjects();
  }, []);

  const loadProjects = async () => {
    try {
      const data = await api.listProjects();
      setProjects(data);
    } catch (error) {
      console.error('Failed to load projects:', error);
      // Fallback for demo
      setProjects([
        {
          id: 1,
          workspace_id: 1,
          name: 'My First Video',
          description: 'A demo project',
          settings: { resolution: '1920x1080' },
          created_by: 1,
          created_at: new Date().toISOString(),
          updated_at: new Date().toISOString(),
        },
        {
          id: 2,
          workspace_id: 1,
          name: 'Summer Vacation',
          description: 'Trip memories',
          settings: { resolution: '1920x1080' },
          created_by: 1,
          created_at: new Date(Date.now() - 86400000).toISOString(),
          updated_at: new Date(Date.now() - 86400000).toISOString(),
        },
      ]);
    }
  };

  const handleCreateProject = async () => {
    if (!newProjectName.trim()) return;
    try {
      const project = await api.createProject({
        workspace_id: 1,
        name: newProjectName,
        created_by: 1,
        settings: { resolution: '1920x1080', fps: 30 },
      });
      setProjects([project, ...projects]);
      setNewProjectName('');
      setIsCreating(false);
      navigate(`/editor/${project.id}`);
    } catch (error) {
      console.error('Failed to create project:', error);
      // Fallback for demo
      const newProject: Project = {
        id: Date.now(),
        workspace_id: 1,
        name: newProjectName,
        settings: { resolution: '1920x1080' },
        created_by: 1,
        created_at: new Date().toISOString(),
      };
      setProjects([newProject, ...projects]);
      setCurrentProject(newProject);
      setNewProjectName('');
      setIsCreating(false);
      navigate(`/editor/${newProject.id}`);
    }
  };

  const handleDeleteProject = async (id: number) => {
    try {
      await api.deleteProject(id);
      setProjects(projects.filter((p) => p.id !== id));
    } catch (error) {
      console.error('Failed to delete project:', error);
      setProjects(projects.filter((p) => p.id !== id));
    }
  };

  const handleDuplicateProject = async (id: number) => {
    try {
      const duplicated = await api.duplicateProject(id);
      setProjects([duplicated, ...projects]);
    } catch (error) {
      console.error('Failed to duplicate project:', error);
    }
  };

  const filteredProjects = projects.filter((p) =>
    p.name.toLowerCase().includes(searchQuery.toLowerCase())
  );

  return (
    <div className="min-h-screen bg-gray-950">
      {/* Header */}
      <header className="border-b border-gray-800 bg-gray-900">
        <div className="max-w-7xl mx-auto px-4 py-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-3">
              <div className="w-10 h-10 rounded-lg bg-gradient-to-br from-primary-500 to-accent-purple flex items-center justify-center">
                <Film size={24} className="text-white" />
              </div>
              <div>
                <h1 className="text-xl font-bold text-white">CloudCut</h1>
                <p className="text-sm text-gray-400">Video Editor</p>
              </div>
            </div>

            <button
              onClick={() => setIsCreating(true)}
              className="flex items-center gap-2 px-4 py-2 rounded-lg bg-primary-600 hover:bg-primary-700 text-white font-medium transition-colors"
            >
              <Plus size={18} />
              New Project
            </button>
          </div>

          {/* Search Bar */}
          <div className="mt-6 flex items-center gap-4">
            <div className="flex-1 relative">
              <Search size={18} className="absolute left-3 top-1/2 -translate-y-1/2 text-gray-500" />
              <input
                type="text"
                placeholder="Search projects..."
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                className="w-full pl-10 pr-4 py-2.5 bg-gray-800 border border-gray-700 rounded-lg text-gray-200 placeholder-gray-500 focus:outline-none focus:border-primary-500"
              />
            </div>
          </div>
        </div>
      </header>

      {/* Projects Grid */}
      <main className="max-w-7xl mx-auto px-4 py-6">
        <div className="mb-4 flex items-center justify-between">
          <h2 className="text-lg font-semibold text-gray-200">Your Projects</h2>
          <span className="text-sm text-gray-500">
            {filteredProjects.length} project{filteredProjects.length !== 1 ? 's' : ''}
          </span>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
          {filteredProjects.map((project) => (
            <ProjectCard
              key={project.id}
              project={project}
              onOpen={() => navigate(`/editor/${project.id}`)}
              onDelete={() => handleDeleteProject(project.id)}
              onDuplicate={() => handleDuplicateProject(project.id)}
            />
          ))}
        </div>

        {filteredProjects.length === 0 && (
          <div className="text-center py-12">
            <Film size={48} className="mx-auto text-gray-600 mb-4" />
            <h3 className="text-lg font-medium text-gray-400 mb-2">No projects yet</h3>
            <p className="text-sm text-gray-500 mb-6">
              Create your first video project to get started
            </p>
            <button
              onClick={() => setIsCreating(true)}
              className="px-4 py-2 rounded-lg bg-primary-600 hover:bg-primary-700 text-white font-medium transition-colors"
            >
              Create Project
            </button>
          </div>
        )}
      </main>

      {/* Create Project Modal */}
      {isCreating && (
        <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
          <div className="bg-gray-900 rounded-lg p-6 w-full max-w-md">
            <h3 className="text-lg font-semibold text-white mb-4">Create New Project</h3>
            <input
              type="text"
              placeholder="Project name"
              value={newProjectName}
              onChange={(e) => setNewProjectName(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && handleCreateProject()}
              autoFocus
              className="w-full px-4 py-2 bg-gray-800 border border-gray-700 rounded-lg text-gray-200 placeholder-gray-500 focus:outline-none focus:border-primary-500 mb-4"
            />
            <div className="flex justify-end gap-2">
              <button
                onClick={() => {
                  setIsCreating(false);
                  setNewProjectName('');
                }}
                className="px-4 py-2 rounded-lg text-gray-400 hover:text-white hover:bg-gray-800 transition-colors"
              >
                Cancel
              </button>
              <button
                onClick={handleCreateProject}
                disabled={!newProjectName.trim()}
                className="px-4 py-2 rounded-lg bg-primary-600 hover:bg-primary-700 text-white font-medium disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
              >
                Create
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

function ProjectCard({
  project,
  onOpen,
  onDelete,
  onDuplicate,
}: {
  project: Project;
  onOpen: () => void;
  onDelete: () => void;
  onDuplicate: () => void;
}) {
  const [showMenu, setShowMenu] = useState(false);

  return (
    <div className="group bg-gray-900 rounded-lg border border-gray-800 hover:border-gray-700 transition-all overflow-hidden">
      {/* Thumbnail */}
      <div
        onClick={onOpen}
        className="aspect-video bg-gray-800 flex items-center justify-center cursor-pointer relative overflow-hidden"
      >
        <div className="w-16 h-16 rounded-full bg-gray-700/50 flex items-center justify-center">
          <Film size={32} className="text-gray-500" />
        </div>
        <div className="absolute inset-0 bg-black/0 group-hover:bg-black/20 transition-colors" />
      </div>

      {/* Info */}
      <div className="p-4">
        <div className="flex items-start justify-between">
          <div className="flex-1 min-w-0">
            <h3
              onClick={onOpen}
              className="font-medium text-gray-200 truncate cursor-pointer hover:text-primary-400 transition-colors"
            >
              {project.name}
            </h3>
            <p className="text-xs text-gray-500 mt-0.5">
              {project.settings?.resolution || '1920x1080'} • 30fps
            </p>
          </div>

          <div className="relative">
            <button
              onClick={(e) => {
                e.stopPropagation();
                setShowMenu(!showMenu);
              }}
              className="p-1.5 rounded hover:bg-gray-800 text-gray-400"
            >
              <MoreVertical size={16} />
            </button>

            {showMenu && (
              <>
                <div
                  className="fixed inset-0 z-40"
                  onClick={() => setShowMenu(false)}
                />
                <div className="absolute right-0 top-full mt-1 w-36 bg-gray-800 rounded-lg shadow-lg border border-gray-700 z-50 py-1">
                  <button
                    onClick={() => {
                      onOpen();
                      setShowMenu(false);
                    }}
                    className="flex items-center gap-2 w-full px-3 py-2 text-sm text-gray-300 hover:bg-gray-700"
                  >
                    <Edit3 size={14} />
                    Open
                  </button>
                  <button
                    onClick={() => {
                      onDuplicate();
                      setShowMenu(false);
                    }}
                    className="flex items-center gap-2 w-full px-3 py-2 text-sm text-gray-300 hover:bg-gray-700"
                  >
                    <Copy size={14} />
                    Duplicate
                  </button>
                  <button
                    onClick={() => {
                      onDelete();
                      setShowMenu(false);
                    }}
                    className="flex items-center gap-2 w-full px-3 py-2 text-sm text-red-400 hover:bg-gray-700"
                  >
                    <Trash2 size={14} />
                    Delete
                  </button>
                </div>
              </>
            )}
          </div>
        </div>

        <div className="flex items-center gap-4 mt-3 text-xs text-gray-500">
          <span className="flex items-center gap-1">
            <Calendar size={12} />
            {new Date(project.created_at).toLocaleDateString()}
          </span>
          {project.updated_at && (
            <span className="flex items-center gap-1">
              <Clock size={12} />
              Edited {new Date(project.updated_at).toLocaleDateString()}
            </span>
          )}
        </div>
      </div>
    </div>
  );
}
